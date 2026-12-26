pub mod detectors;
pub mod stream;
pub mod vault;
use crate::{Error, MAX, Result};
pub use vault::Vault;
pub fn mask(s: &str, hits: &[(usize, usize, &str)], v: &mut Vault) -> Result<String> {
    let mut out = String::new();
    let mut pos = 0;
    for &(a, b, k) in hits.iter().chain(std::iter::once(&(s.len(), s.len(), ""))) {
        let mut literal = &s[pos..a];
        while let Some(i) = literal.find("[[") {
            out.push_str(&literal[..i]);
            out.push_str(&v.intern("LIT", "[["));
            literal = &literal[i + 2..];
            if out.len() > MAX {
                return Err(Error::Limit);
            }
        }
        out.push_str(literal);
        if b > a {
            out.push_str(&v.intern(k, &s[a..b]))
        }
        if out.len() > MAX {
            return Err(Error::Limit);
        }
        pos = b;
    }
    Ok(out)
}
