use super::*;
use std::{collections::BTreeMap, io::BufRead};
pub const VERSION: &str = "2026-07-28";
pub struct Server {
    cfg: Arc<Config>,
    st: State,
    allow: bool,
    refs: BTreeMap<String, String>,
}
pub fn error(id: &Value, code: i32, msg: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":msg}})
}
fn tools() -> Value {
    let names = [
        ("ctp_pack", "Pack and mask text for a model", vec!["text"]),
        (
            "ctp_expand",
            "Expand one scoped masked reference",
            vec!["id"],
        ),
        ("ctp_shield", "Mask text locally", vec!["text"]),
        (
            "ctp_unshield",
            "Restore tokens for a trusted local client with explicit approval",
            vec!["text"],
        ),
        ("ctp_stats", "Read aggregate counters", vec![]),
        (
            "ctp_verify_receipt",
            "Verify a signed receipt JSON string against a trusted hex public key",
            vec!["receipt", "pubkey"],
        ),
    ];
    let tools:Vec<_>=names.into_iter().map(|(name,description,fields)|{
 let mut props=json!({});for field in &fields{props[*field]=json!({"type":"string"})}
 json!({"name":name,"description":description,"inputSchema":{"type":"object","properties":props,"required":fields,"additionalProperties":false}})
 }).collect();
    json!({"tools":tools,"ttlMs":0,"cacheScope":"private"})
}
impl Server {
    pub fn new(cfg: Arc<Config>, allow: bool) -> Self {
        Self {
            st: cfg.engine.state(now()),
            cfg,
            allow,
            refs: BTreeMap::new(),
        }
    }
    fn call(&mut self, q: &Value) -> Res<Value> {
        if self.st.vault.expires_at <= now() {
            self.st = self.cfg.engine.state(now());
            self.refs.clear()
        }
        let args = &q["params"]["arguments"];
        let field = |k: &str| args[k].as_str().ok_or(Error::Wire);
        let name = q["params"]["name"].as_str().ok_or(Error::Wire)?;
        let text = match name {
            "ctp_pack" | "ctp_shield" => {
                let start = Instant::now();
                let mut e = self.cfg.engine.transform(
                    field("text")?,
                    if name == "ctp_pack" {
                        Mode::Pipe
                    } else {
                        Mode::Shield
                    },
                    &mut self.st,
                    now(),
                )?;
                self.cfg.finish(&mut e, start)?;
                for p in &e.pointers {
                    self.refs.insert(p.id.clone(), p.digest.clone());
                }
                e.payload
            }
            "ctp_expand" => self
                .st
                .store
                .get(
                    self.refs
                        .get(field("id")?.trim_start_matches("@ref:"))
                        .ok_or(Error::Missing)?,
                )?
                .to_owned(),
            "ctp_unshield" if self.allow => self.st.vault.restore(field("text")?, now())?,
            "ctp_stats" => disk::stats()?.to_string(),
            "ctp_verify_receipt" => {
                let r: Receipt = serde_json::from_str(field("receipt")?)?;
                let mut pk = [0; 32];
                hex::decode_to_slice(field("pubkey")?, &mut pk)?;
                r.verify(Some(&pk), None, None)?;
                "verified".into()
            }
            _ => return Err(Error::Policy.into()),
        };
        Ok(json!({"content":[{"type":"text","text":text}],"isError":false}))
    }
    pub fn rpc(&mut self, q: Value) -> Option<Value> {
        let id = &q["id"];
        let method = q["method"].as_str().unwrap_or("");
        if q["jsonrpc"] != "2.0" || method.is_empty() {
            return Some(error(id, -32600, "invalid request"));
        }
        if id.is_null() {
            return None;
        }
        let info = json!({"name":"ctp","version":env!("CARGO_PKG_VERSION")});
        let result=match method{
 "server/discover"=>json!({"supportedVersions":[VERSION],"capabilities":{"tools":{}},"_meta":{"io.modelcontextprotocol/serverInfo":info},"ttlMs":0,"cacheScope":"private"}),
 "initialize"=>json!({"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":info}),
 "ping"=>json!({}),"tools/list"=>tools(),
 "tools/call"=>self.call(&q).unwrap_or_else(|_|json!({"isError":true,"content":[{"type":"text","text":"operation blocked or invalid local state"}]})),
 _=>return Some(error(id,-32601,"method not found"))
 };
        Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
    }
}
pub fn stdio(cfg: Arc<Config>, allow: bool) -> Res<()> {
    let mut srv = Server::new(cfg, allow);
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.len() > ctp_core::MAX {
            return Err(Error::Limit.into());
        }
        let res = match serde_json::from_str(&line) {
            Ok(q) => srv.rpc(q),
            Err(_) => Some(error(&Value::Null, -32700, "parse error")),
        };
        if let Some(r) = res {
            writeln!(out, "{r}")?;
            out.flush()?
        }
    }
    Ok(())
}
