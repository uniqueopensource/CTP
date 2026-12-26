use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use zeroize::Zeroize;
#[derive(Serialize, Deserialize, Default)]
pub struct Vault {
    forward: BTreeMap<String, String>,
    values: BTreeMap<String, String>,
    counts: BTreeMap<String, u64>,
    pub expires_at: u64,
}
impl Drop for Vault {
    fn drop(&mut self) {
        for x in self.values.values_mut() {
            x.zeroize()
        }
    }
}
impl Vault {
    pub fn check(&mut self, now: u64) -> Result<()> {
        if now >= self.expires_at {
            *self = Self::default();
            return Err(Error::Missing);
        }
        Ok(())
    }
    pub(crate) fn intern(&mut self, kind: &str, raw: &str) -> String {
        let hash = blake3::hash(raw.as_bytes()).to_hex().to_string();
        if let Some(t) = self.forward.get(&hash) {
            return t.clone();
        }
        let n = self.counts.entry(kind.to_string()).or_default();
        *n += 1;
        let key = format!("[[{kind}_{n}]]");
        self.values.insert(key.clone(), raw.into());
        self.forward.insert(hash, key.clone());
        key
    }
    pub(crate) fn resolve<'a>(&'a self, key: &'a str) -> &'a str {
        self.values.get(key).map_or(key, String::as_str)
    }
    pub fn restore(&mut self, s: &str, now: u64) -> Result<String> {
        let mut d = super::stream::Decoder::default();
        d.push(self, s.as_bytes(), true, now)
    }
}
