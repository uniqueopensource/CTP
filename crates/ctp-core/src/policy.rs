use crate::{Error, Result};
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Policy {
    pub id: String,
    pub fail_closed: bool,
    pub pack: Pack,
    pub shield: Shield,
    pub receipt: ReceiptConfig,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Pack {
    pub min_bytes: usize,
    pub max_tokens: usize,
    pub content_type: String,
    pub preserve: Vec<String>,
    pub globs: Vec<String>,
    pub focus: Vec<String>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Shield {
    pub disabled: Vec<String>,
    pub allow_domains: Vec<String>,
    pub custom: Vec<String>,
    pub entropy: f64,
    pub ttl_secs: u64,
}
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReceiptConfig {
    pub signing_key: String,
    pub audit: String,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            id: "default.1".into(),
            fail_closed: true,
            pack: Pack::default(),
            shield: Shield::default(),
            receipt: ReceiptConfig::default(),
        }
    }
}
impl Default for Pack {
    fn default() -> Self {
        Self {
            min_bytes: 256,
            max_tokens: 0,
            content_type: "auto".into(),
            preserve: vec![],
            globs: vec![],
            focus: vec![],
        }
    }
}
impl Default for Shield {
    fn default() -> Self {
        Self {
            disabled: vec![],
            allow_domains: vec![],
            custom: vec![],
            entropy: 4.5,
            ttl_secs: 1800,
        }
    }
}
pub fn valid_id(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._".contains(&b))
}
impl Policy {
    pub fn parse(src: &str) -> Result<Self> {
        let p: Self = toml::from_str(src).map_err(|_| Error::Policy)?;
        if !valid_id(&p.id)
            || p.shield.ttl_secs == 0
            || !(0.0..=8.0).contains(&p.shield.entropy)
            || !matches!(
                p.pack.content_type.as_str(),
                "auto"
                    | "html"
                    | "text"
                    | "markdown"
                    | "logs"
                    | "json"
                    | "table"
                    | "csv"
                    | "tsv"
                    | "rust"
                    | "javascript"
                    | "typescript"
                    | "python"
                    | "java"
                    | "go"
                    | "c"
                    | "sql"
                    | "code"
            )
        {
            return Err(Error::Policy);
        }
        Ok(p)
    }
}
