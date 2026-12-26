#![forbid(unsafe_code)]
pub mod detect;
pub mod envelope;
pub mod pack;
pub mod policy;
pub mod receipt;
pub mod shield;
pub mod store;
pub mod tokens;
pub use envelope::{Envelope, Mode, Stats};
pub use policy::Policy;
pub use receipt::Receipt;
use regex::Regex;
use serde::{Deserialize, Serialize};
pub use store::{MemoryStore, Store};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
pub const MAX: usize = 16 * 1024 * 1024;
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid envelope or encoding")]
    Wire,
    #[error("policy is invalid or blocked this operation")]
    Policy,
    #[error("receipt or block failed verification")]
    Integrity,
    #[error("unavailable or expired local state")]
    Missing,
    #[error("context exceeds size limit")]
    Limit,
}
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Serialize, Deserialize, Default)]
pub struct State {
    pub store: MemoryStore,
    pub vault: shield::Vault,
}
impl State {
    pub fn restore(&mut self, e: &Envelope, now: u64) -> Result<String> {
        e.check()?;
        self.vault.check(now)?;
        let mut x = store::expand(&e.payload, &e.pointers, &self.store)?;
        if matches!(e.mode, Mode::Shield | Mode::Pipe) {
            x = self.vault.restore(&x, now)?
        }
        e.receipt.compare(Some(&x), None)?;
        Ok(x)
    }
}
pub struct Engine {
    policy: Policy,
    pub policy_hash: String,
    custom: Vec<Regex>,
    keep: pack::Rules,
}
impl Engine {
    pub fn new(src: &str) -> Result<Self> {
        let policy = Policy::parse(src)?;
        let re = |p: &String| Regex::new(p).map_err(|_| Error::Policy);
        let custom = policy
            .shield
            .custom
            .iter()
            .map(re)
            .collect::<Result<Vec<_>>>()?;
        if custom.iter().any(|r| r.is_match("")) {
            return Err(Error::Policy);
        }
        let mut patterns = policy
            .pack
            .preserve
            .iter()
            .map(re)
            .collect::<Result<Vec<_>>>()?;
        for g in &policy.pack.globs {
            patterns.push(re(&regex::escape(g)
                .replace(r"\*", ".*")
                .replace(r"\?", "."))?)
        }
        shield::detectors::Detectors::shared()?;
        Ok(Self {
            policy,
            policy_hash: receipt::sha(src),
            custom,
            keep: pack::Rules { patterns },
        })
    }
    pub fn policy(&self) -> &Policy {
        &self.policy
    }
    pub fn state(&self, now: u64) -> State {
        let mut v = State::default();
        v.vault.expires_at = now.saturating_add(self.policy.shield.ttl_secs);
        v
    }
    pub fn transform(&self, x: &str, mode: Mode, st: &mut State, now: u64) -> Result<Envelope> {
        if x.len() > MAX {
            return Err(Error::Limit);
        }
        st.vault.check(now)?;
        let opt = &self.policy.pack;
        let kind = if opt.content_type == "auto" {
            detect::classify(x)
        } else {
            &opt.content_type
        };
        let mut masked = 0;
        let view = if matches!(mode, Mode::Pipe | Mode::Shield) {
            let hits =
                shield::detectors::Detectors::shared()?.find(x, &self.policy.shield, &self.custom);
            masked = hits.len();
            shield::mask(x, &hits, &mut st.vault)?
        } else {
            x.into()
        };
        let (payload, pointers) = if matches!(mode, Mode::Pack | Mode::Pipe) {
            pack::pack(&view, kind, opt, &self.keep, &mut st.store)?
        } else {
            (view, vec![])
        };
        let a = tokens::estimate(x);
        let b = tokens::estimate(&payload);
        if self.policy.fail_closed && opt.max_tokens > 0 && b > opt.max_tokens {
            return Err(Error::Policy);
        }
        let stats = Stats {
            input_bytes: x.len(),
            output_bytes: payload.len(),
            est_tokens_in: a,
            est_tokens_out: b,
            savings_pct: (100 * (a as i64 - b as i64))
                .checked_div(a as i64)
                .unwrap_or_default(),
            masked_count: masked,
            content_type: kind.into(),
            latency_us: 0,
        };
        let ts = OffsetDateTime::from_unix_timestamp(i64::try_from(now).map_err(|_| Error::Wire)?)
            .map_err(|_| Error::Wire)?
            .format(&Rfc3339)
            .map_err(|_| Error::Wire)?;
        let receipt = Receipt::new(
            mode,
            x,
            &payload,
            (&self.policy.id, &self.policy_hash),
            &stats,
            &pointers,
            &ts,
        )?;
        Ok(Envelope {
            ctp_version: "1.0".into(),
            mode,
            payload,
            pointers,
            stats,
            receipt,
        })
    }
}
