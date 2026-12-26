use crate::{Error, Result, policy::Shield};
use aho_corasick::AhoCorasick;
use regex::Regex;
use std::{net::IpAddr, sync::LazyLock};
pub struct Detectors {
    patterns: Vec<(&'static str, Regex)>,
    prefix: AhoCorasick,
}
type Hit = (usize, usize, &'static str);
const PREFIXES: &[&str] = &[
    "sk-",
    "ghp_",
    "github_pat_",
    "gho_",
    "ghs_",
    "AKIA",
    "ASIA",
    "AIza",
    "sk_live_",
    "sk_test_",
    "rk_live_",
    "xox",
    "SG.",
    "hf_",
    "npm_",
    "pypi-",
    "SK",
    "AC",
    "glpat-",
    "GOCSPX-",
];
fn luhn(s: &str) -> bool {
    let digits: Vec<_> = s.bytes().filter(u8::is_ascii_digit).collect();
    (13..=19).contains(&digits.len())
        && digits.iter().any(|b| *b != b'0')
        && digits
            .iter()
            .rev()
            .enumerate()
            .map(|(i, d)| {
                let v = u32::from(d - b'0') * (1 + (i % 2) as u32);
                if v > 9 { v - 9 } else { v }
            })
            .sum::<u32>()
            .is_multiple_of(10)
}
fn iban(s: &str) -> bool {
    let mut r = 0;
    for b in s
        .bytes()
        .skip(4)
        .chain(s.bytes().take(4))
        .filter(|b| *b != b' ')
    {
        r = if b.is_ascii_digit() {
            r * 10 + u32::from(b - b'0')
        } else {
            r * 100 + u32::from(b - b'A' + 10)
        } % 97;
    }
    r == 1
}
fn entropy(s: &str, threshold: f64) -> bool {
    if threshold <= 0.0
        || s.len() > 128
        || ([32, 40, 64].contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit()))
        || (s.len() == 36
            && s.matches('-').count() == 4
            && s.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-'))
    {
        return false;
    }
    let mut counts = [0u32; 256];
    for b in s.bytes() {
        counts[b as usize] += 1
    }
    let h = counts
        .into_iter()
        .filter(|n| *n != 0)
        .map(|n| {
            let p = n as f64 / s.len() as f64;
            -p * p.log2()
        })
        .sum::<f64>();
    h >= threshold
        && s.bytes().any(|b| b.is_ascii_digit())
        && s.bytes().any(|b| b.is_ascii_alphabetic())
}
impl Detectors {
    fn new() -> Result<Self> {
        let mut patterns = Vec::new();
        for (k, p) in [
            (
                "KEY",
                r"(?s)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----",
            ),
            (
                "KEY",
                r"(?m)(?:ssh-(?:rsa|ed25519|dss)|ecdsa-sha2-\S+)\s+[A-Za-z0-9+/=]{16,}",
            ),
            (
                "KEY",
                r#"(?i)(?:aws_secret_access_key|awssecretaccesskey|api[_-]?key|password|client_secret|access_token|secret_key|authorization)["']?\s*[:=]\s*["']?(?:bearer\s+)?([^\s"',;}\]]{4,})"#,
            ),
            ("KEY", r"(?i)\bBearer\s+([a-z0-9._~+/=-]{8,})"),
            (
                "DB_URI",
                r#"(?i)\b(?:postgres(?:ql)?|mysql|mariadb|mongodb(?:\+srv)?|rediss?|mssql|sqlserver|amqps?)://[^\s"'<>]*:[^\s"'<>]+@[^\s"'<>]+"#,
            ),
            (
                "JWT",
                r"\beyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+",
            ),
            (
                "URL_INT",
                r#"(?i)https?://(?:localhost|[\w.-]+\.(?:local|internal|corp)|10\.[\d.]+|192\.168\.[\d.]+|172\.(?:1[6-9]|2\d|3[01])\.[\d.]+)(?:[:/][^\s"'<>]*)?"#,
            ),
            (
                "EMAIL",
                r"(?i)[a-z0-9.!#$%&'*+/=?^_\x60{|}~-]+@[a-z0-9-]+(?:\.[a-z0-9-]+)+",
            ),
            ("IPV4", r"\b(?:[0-9]{1,3}\.){3}[0-9]{1,3}\b"),
            ("IPV6", r"(?i)(?:[0-9a-f]{0,4}:){2,7}[0-9a-f]{0,4}"),
            (
                "SSN",
                r"\b[0-9]{3}-[0-9]{2}-[0-9]{4}\b|\b[2-9][0-9]{3} [0-9]{4} [0-9]{4}\b",
            ),
            (
                "IBAN",
                r"\b[A-Z]{2}[0-9]{2}(?:[A-Z0-9]{11,30}|(?: [A-Z0-9]{4}){2,7}(?: [A-Z0-9]{1,4})?)\b",
            ),
            ("CC", r"\b[0-9](?:[ -]?[0-9]){12,18}\b"),
            (
                "PHONE",
                r"(?:\+[1-9][0-9]{0,2}[ .-]?)?(?:\([0-9]{3}\)|\b[0-9]{3})[ .-]?[0-9]{3}[ .-]?[0-9]{4}\b|\+[1-9][0-9]{7,14}\b",
            ),
            ("ENTROPY", r"[A-Za-z0-9_+/=-]{24,}"),
        ] {
            patterns.push((k, Regex::new(p).map_err(|_| Error::Policy)?))
        }
        Ok(Self {
            patterns,
            prefix: AhoCorasick::new(PREFIXES).map_err(|_| Error::Policy)?,
        })
    }
    pub fn shared() -> Result<&'static Self> {
        static D: LazyLock<Result<Detectors>> = LazyLock::new(Detectors::new);
        D.as_ref().map_err(|_| Error::Policy)
    }
    pub fn find(&self, s: &str, rules: &Shield, custom: &[Regex]) -> Vec<Hit> {
        let enabled = |k: &str| !rules.disabled.iter().any(|d| d == k);
        let mut hits = vec![];
        if enabled("KEY") {
            let mut prev = 0;
            for m in self.prefix.find_iter(s) {
                if m.start() < prev {
                    continue;
                }
                let prefix = PREFIXES[m.pattern().as_usize()];
                let len = s[m.end()..]
                    .bytes()
                    .take_while(|b| b.is_ascii_alphanumeric() || b"_-./+=".contains(b))
                    .count();
                if len >= 8 && (!matches!(prefix, "SK" | "AC") || len >= 32) {
                    prev = m.end() + len;
                    hits.push((m.start(), prev, "KEY"))
                }
            }
        }
        for &(kind, ref re) in &self.patterns {
            if !enabled(kind) || kind == "ENTROPY" && (!enabled("KEY") || rules.entropy == 0.0) {
                continue;
            }
            for cap in re.captures_iter(s) {
                let Some(m) = cap.get(1).or_else(|| cap.get(0)) else {
                    continue;
                };
                let x = m.as_str();
                if match kind {
                    "EMAIL" => x.split_once('@').is_some_and(|(_, d)| {
                        rules
                            .allow_domains
                            .iter()
                            .any(|a| a.eq_ignore_ascii_case(d))
                    }),
                    "IPV4" | "IPV6" => x.parse::<IpAddr>().is_err(),
                    "CC" => !luhn(x),
                    "IBAN" => !iban(x),
                    "ENTROPY" => !entropy(x, rules.entropy),
                    _ => false,
                } {
                    continue;
                }
                hits.push((
                    m.start(),
                    m.end(),
                    if kind == "ENTROPY" { "KEY" } else { kind },
                ))
            }
        }
        if enabled("CUSTOM") {
            for re in custom {
                for m in re.find_iter(s) {
                    if !m.is_empty() {
                        hits.push((m.start(), m.end(), "CUSTOM"))
                    }
                }
            }
        }
        hits.sort_by_key(|h| (h.0, std::cmp::Reverse(h.1)));
        let mut merged: Vec<Hit> = vec![];
        for h in hits {
            if let Some(last) = merged.last_mut()
                && h.0 < last.1
            {
                last.1 = last.1.max(h.1);
                continue;
            }
            merged.push(h)
        }
        merged
    }
}
