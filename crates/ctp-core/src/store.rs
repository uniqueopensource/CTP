use crate::{Error, MAX, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use zeroize::Zeroize;
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Pointer {
    pub id: String,
    pub start: usize,
    pub end: usize,
    pub digest: String,
}
pub trait Store {
    fn put(&mut self, text: &str) -> Result<String>;
    fn get(&self, digest: &str) -> Result<&str>;
}
#[derive(Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MemoryStore(BTreeMap<String, String>);
impl Drop for MemoryStore {
    fn drop(&mut self) {
        for s in self.0.values_mut() {
            s.zeroize()
        }
    }
}
impl Store for MemoryStore {
    fn put(&mut self, text: &str) -> Result<String> {
        let h = blake3::hash(text.as_bytes()).to_hex().to_string();
        if self
            .0
            .range(h[..8].to_owned()..)
            .next()
            .is_some_and(|(k, _)| k.starts_with(&h[..8]) && k != &h)
        {
            return Err(Error::Integrity);
        }
        self.0.entry(h.clone()).or_insert_with(|| text.into());
        Ok(h)
    }
    fn get(&self, h: &str) -> Result<&str> {
        let s = self.0.get(h).ok_or(Error::Missing)?;
        if blake3::hash(s.as_bytes()).to_hex().as_str() != h {
            return Err(Error::Integrity);
        }
        Ok(s)
    }
}
pub fn expand(s: &str, pointers: &[Pointer], store: &impl Store) -> Result<String> {
    let mut out = String::new();
    let mut last = 0;
    for p in pointers {
        let gap = s.get(last..p.start).ok_or(Error::Integrity)?;
        let part = s.get(p.start..p.end).ok_or(Error::Integrity)?;
        if p.digest.get(..8) != Some(&p.id) || !part.contains(&format!("@ref:{}", p.id)) {
            return Err(Error::Integrity);
        }
        let block = store.get(&p.digest)?;
        if out.len() + gap.len() + block.len() > MAX {
            return Err(Error::Limit);
        }
        out.push_str(gap);
        out.push_str(block);
        last = p.end;
    }
    if out.len() + s.len() - last > MAX {
        return Err(Error::Limit);
    }
    out.push_str(&s[last..]);
    Ok(out)
}
