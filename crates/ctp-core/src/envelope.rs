use crate::{Error, MAX, Result, receipt::Receipt, store::Pointer};
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    #[serde(rename = "pack")]
    Pack,
    #[serde(rename = "shield")]
    Shield,
    #[serde(rename = "pack+shield")]
    Pipe,
    #[serde(rename = "passthrough")]
    Passthrough,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct Stats {
    pub input_bytes: usize,
    pub output_bytes: usize,
    pub est_tokens_in: usize,
    pub est_tokens_out: usize,
    pub savings_pct: i64,
    pub masked_count: usize,
    pub latency_us: u64,
    pub content_type: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    pub ctp_version: String,
    pub mode: Mode,
    pub payload: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pointers: Vec<Pointer>,
    pub stats: Stats,
    pub receipt: Receipt,
}
impl Envelope {
    pub fn encode(&self, cbor: bool) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        if cbor {
            ciborium::into_writer(self, &mut out).map_err(|_| Error::Wire)?
        } else {
            serde_json::to_writer(&mut out, self).map_err(|_| Error::Wire)?
        }
        Ok(out)
    }
    pub fn decode(mut bytes: &[u8], cbor: bool) -> Result<Self> {
        if bytes.len() > MAX * 8 {
            return Err(Error::Limit);
        }
        let e: Self = if cbor {
            let item = ciborium::from_reader(&mut bytes).map_err(|_| Error::Wire)?;
            if !bytes.is_empty() {
                return Err(Error::Wire);
            }
            item
        } else {
            serde_json::from_slice(bytes).map_err(|_| Error::Wire)?
        };
        e.check()?;
        Ok(e)
    }
    pub fn check(&self) -> Result<()> {
        let r = &self.receipt;
        let s = &self.stats;
        let pct = (100_i128 * (s.est_tokens_in as i128 - s.est_tokens_out as i128))
            .checked_div(s.est_tokens_in as i128)
            .unwrap_or_default();
        if self.ctp_version != "1.0"
            || s.input_bytes > MAX
            || s.output_bytes > MAX
            || s.est_tokens_in != s.input_bytes.div_ceil(4)
            || s.est_tokens_out != s.output_bytes.div_ceil(4)
            || s.savings_pct as i128 != pct
            || r.mode != self.mode
            || r.masked_count != s.masked_count
            || r.input_bytes != s.input_bytes
            || r.output_bytes != s.output_bytes
            || r.est_tokens_in != s.est_tokens_in
            || r.est_tokens_out != s.est_tokens_out
            || r.pointers_hash != crate::receipt::index_hash(&self.pointers)?
        {
            return Err(Error::Integrity);
        }
        r.compare(None, Some(&self.payload))
    }
}
