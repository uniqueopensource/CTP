use crate::{Error, Mode, Result, Stats, store::Pointer};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
pub fn sha(x: impl AsRef<[u8]>) -> String {
    hex::encode(Sha256::digest(x))
}
fn canonical(v: &impl Serialize) -> Result<Vec<u8>> {
    let value = serde_json::to_value(v).map_err(|_| Error::Wire)?;
    serde_json::to_vec(&value).map_err(|_| Error::Wire)
}
pub fn index_hash(p: &[Pointer]) -> Result<String> {
    Ok(sha(canonical(&p)?))
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub hash_in: String,
    pub hash_out: String,
    pub policy_id: String,
    pub policy_hash: String,
    pub timestamp_rfc3339: String,
    pub mode: Mode,
    pub input_bytes: usize,
    pub output_bytes: usize,
    pub est_tokens_in: usize,
    pub est_tokens_out: usize,
    pub masked_count: usize,
    pub pointers_hash: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature_ed25519: Option<String>,
}
impl Receipt {
    pub fn compare(&self, input: Option<&str>, output: Option<&str>) -> Result<()> {
        if ![
            &self.hash_in,
            &self.hash_out,
            &self.policy_hash,
            &self.pointers_hash,
        ]
        .iter()
        .all(|x| {
            x.len() == 64
                && x.bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        }) || !crate::policy::valid_id(&self.policy_id)
            || OffsetDateTime::parse(&self.timestamp_rfc3339, &Rfc3339).is_err()
            || input.is_some_and(|s| sha(s) != self.hash_in || s.len() != self.input_bytes)
            || output.is_some_and(|s| sha(s) != self.hash_out || s.len() != self.output_bytes)
        {
            return Err(Error::Integrity);
        }
        Ok(())
    }
    pub fn sign(&mut self, seed: &[u8; 32]) -> Result<()> {
        self.signature_ed25519 = None;
        self.signature_ed25519 = Some(hex::encode(
            SigningKey::from_bytes(seed)
                .sign(&canonical(self)?)
                .to_bytes(),
        ));
        Ok(())
    }
    pub fn verify(
        &self,
        pk: Option<&[u8; 32]>,
        input: Option<&str>,
        output: Option<&str>,
    ) -> Result<()> {
        self.compare(input, output)?;
        match (&self.signature_ed25519, pk) {
            (Some(sig), Some(k)) => {
                let mut r = self.clone();
                r.signature_ed25519 = None;
                let bytes = hex::decode(sig).map_err(|_| Error::Integrity)?;
                let signature = Signature::from_slice(&bytes).map_err(|_| Error::Integrity)?;
                VerifyingKey::from_bytes(k)
                    .map_err(|_| Error::Integrity)?
                    .verify_strict(&canonical(&r)?, &signature)
                    .map_err(|_| Error::Integrity)
            }
            (None, None) if input.is_some() || output.is_some() => Ok(()),
            _ => Err(Error::Integrity),
        }
    }
    pub fn new(
        mode: Mode,
        input: &str,
        output: &str,
        policy: (&str, &str),
        s: &Stats,
        p: &[Pointer],
        timestamp: &str,
    ) -> Result<Self> {
        Ok(Self {
            mode,
            hash_in: sha(input),
            hash_out: sha(output),
            policy_id: policy.0.into(),
            policy_hash: policy.1.into(),
            timestamp_rfc3339: timestamp.into(),
            input_bytes: s.input_bytes,
            output_bytes: s.output_bytes,
            est_tokens_in: s.est_tokens_in,
            est_tokens_out: s.est_tokens_out,
            masked_count: s.masked_count,
            pointers_hash: index_hash(p)?,
            signature_ed25519: None,
        })
    }
}
