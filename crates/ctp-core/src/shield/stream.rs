use super::Vault;
use crate::{Error, MAX, Result};
use zeroize::Zeroize;
#[derive(Default)]
pub struct Decoder {
    pending: Vec<u8>,
}
impl Drop for Decoder {
    fn drop(&mut self) {
        self.pending.zeroize()
    }
}
impl Decoder {
    pub fn push(&mut self, v: &mut Vault, chunk: &[u8], eof: bool, now: u64) -> Result<String> {
        v.check(now)?;
        if self.pending.len() + chunk.len() > MAX {
            return Err(Error::Limit);
        }
        self.pending.extend_from_slice(chunk);
        let bytes = &self.pending;
        let s = match std::str::from_utf8(bytes) {
            Ok(x) => x,
            Err(e) if !eof && e.error_len().is_none() => {
                std::str::from_utf8(&bytes[..e.valid_up_to()]).map_err(|_| Error::Wire)?
            }
            _ => return Err(Error::Wire),
        };
        let mut i = 0;
        let mut output = String::new();
        while i < s.len() {
            if output.len() > MAX {
                return Err(Error::Limit);
            }
            let rest = &s[i..];
            if !rest.starts_with('[') {
                let n = rest.find('[').unwrap_or(rest.len());
                output.push_str(&rest[..n]);
                i += n;
                continue;
            }
            if rest == "[" && !eof {
                break;
            }
            if let Some(tag) = rest.strip_prefix("[[") {
                let n = tag
                    .bytes()
                    .take(48)
                    .take_while(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
                    .count();
                let tail = &tag[n..];
                if !eof && n < 48 && (tail.is_empty() || tail == "]") {
                    break;
                }
                if tail.starts_with("]]") && n > 0 {
                    let val = v.resolve(&rest[..n + 4]);
                    if output.len() + val.len() > MAX {
                        return Err(Error::Limit);
                    }
                    output.push_str(val);
                    i += n + 4;
                    continue;
                }
            }
            output.push('[');
            i += 1;
        }
        self.pending.drain(..i);
        Ok(output)
    }
}
