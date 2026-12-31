use super::*;
use axum::{
    Json, Router,
    body::{Body, Bytes},
    extract::{DefaultBodyLimit, State as Shared},
    http::{HeaderMap, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use ctp_core::shield::stream::Decoder;
use futures_util::StreamExt;
use std::{collections::BTreeMap, sync::Mutex};
use tokio::net::TcpListener;
#[derive(Default)]
struct Summary {
    saved: usize,
    masks: usize,
    us: u64,
    last: String,
}
#[derive(Clone)]
struct App {
    cfg: Arc<Config>,
    client: reqwest::Client,
    summary: Arc<Mutex<Summary>>,
    mcp: Arc<Mutex<mcp_server::Server>>,
    blocks: Arc<Mutex<BTreeMap<String, (u64, String)>>>,
}
fn local(h: &HeaderMap) -> bool {
    !h.contains_key("origin")
        && h.get("host")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(':').next())
            .is_some_and(|s| s == "localhost" || s == "127.0.0.1")
}
fn app(cfg: Arc<Config>, mcp: bool, allow: bool, summary: Arc<Mutex<Summary>>) -> Res<Router> {
    let state = App {
        mcp: Arc::new(Mutex::new(mcp_server::Server::new(cfg.clone(), allow))),
        cfg,
        summary,
        blocks: Default::default(),
        client: reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_secs(180))
            .build()?,
    };
    let router = if mcp {
        Router::new().route("/mcp", post(rpc))
    } else {
        Router::new()
            .route(
                "/ctp/health",
                get(|| async { Json(json!({"ok":true,"version":"1.0"})) }),
            )
            .route(
                "/ctp/stats",
                get(|h: HeaderMap| async move {
                    if !local(&h) {
                        return StatusCode::FORBIDDEN.into_response();
                    }
                    match disk::stats() {
                        Ok(v) => Json(v).into_response(),
                        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
                    }
                }),
            )
            .route("/ctp/expand", post(expand))
            .route("/ctp/transform", post(transport))
            .fallback(post(forward))
    };
    Ok(router
        .layer(DefaultBodyLimit::max(ctp_core::MAX))
        .with_state(state))
}
pub async fn serve(cfg: Arc<Config>, port: u16, mcp: bool, allow: bool) -> Res<()> {
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    axum::serve(listener, app(cfg, mcp, allow, Default::default())?).await?;
    Ok(())
}
async fn rpc(Shared(a): Shared<App>, h: HeaderMap, Json(q): Json<Value>) -> Response {
    if !local(&h) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let hd = |n: &str| h.get(n).and_then(|v| v.to_str().ok()).unwrap_or("");
    let name = hd("mcp-name");
    let decoded = name
        .strip_prefix("=?base64?")
        .and_then(|s| s.strip_suffix("?="))
        .and_then(|s| STANDARD.decode(s).ok())
        .and_then(|x| String::from_utf8(x).ok());
    if hd("mcp-protocol-version") != mcp_server::VERSION
        || q["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"] != mcp_server::VERSION
        || q["method"] != hd("mcp-method")
        || q["method"] == "tools/call" && q["params"]["name"] != decoded.as_deref().unwrap_or(name)
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(mcp_server::error(&q["id"], -32020, "header mismatch")),
        )
            .into_response();
    }
    match a.mcp.lock() {
        Ok(mut s) => match s.rpc(q) {
            Some(r) => Json(r).into_response(),
            None => StatusCode::ACCEPTED.into_response(),
        },
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
fn remember(a: &App, st: &State, e: &Envelope) -> Res<()> {
    if e.pointers.is_empty() {
        return Ok(());
    }
    let mut blocks = a.blocks.lock().map_err(|_| Error::Missing)?;
    let t = now();
    blocks.retain(|_, (end, _)| *end > t);
    let mut used: usize = blocks.values().map(|(_, s)| s.len()).sum();
    for p in &e.pointers {
        let val = st.store.get(&p.digest)?;
        if blocks.len() >= 1024 || used + val.len() > 64 * 1024 * 1024 {
            return Err(Error::Limit.into());
        }
        if !blocks.contains_key(&p.digest) {
            used += val.len()
        }
        blocks.insert(p.digest.clone(), (st.vault.expires_at, val.into()));
    }
    Ok(())
}
async fn transport(Shared(a): Shared<App>, h: HeaderMap, b: Bytes) -> Response {
    if !local(&h) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let header = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).unwrap_or("");
    if !matches!(header("content-encoding"), "" | "identity") {
        return StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response();
    }
    let wants = header("accept-encoding")
        .split(',')
        .any(|x| x.trim().eq_ignore_ascii_case("ctp"));
    if !wants {
        return StatusCode::NOT_ACCEPTABLE.into_response();
    }
    let binary = header("accept").contains("application/ctp+cbor");
    let run = || -> Res<Response> {
        let start = Instant::now();
        let mut state = a.cfg.engine.state(now());
        let mut e =
            a.cfg
                .engine
                .transform(std::str::from_utf8(&b)?, Mode::Pipe, &mut state, now())?;
        a.cfg.finish(&mut e, start)?;
        remember(&a, &state, &e)?;
        let s = &e.stats;
        Ok(Response::builder()
            .header("content-encoding", "ctp")
            .header("vary", "Accept-Encoding, Accept")
            .header(
                "content-type",
                if binary {
                    "application/ctp+cbor"
                } else {
                    "application/ctp+json"
                },
            )
            .header("cache-control", "no-store")
            .header("x-ctp-version", "1.0")
            .header("x-ctp-mode", "pack+shield")
            .header(
                "x-ctp-receipt",
                URL_SAFE_NO_PAD.encode(serde_json::to_vec(&e.receipt)?),
            )
            .header(
                "x-ctp-stats",
                format!(
                    "in={};out={};masked={};ms={:.3}",
                    s.input_bytes,
                    s.output_bytes,
                    s.masked_count,
                    s.latency_us as f64 / 1000.
                ),
            )
            .body(Body::from(e.encode(binary)?))?)
    };
    run().unwrap_or_else(|_| StatusCode::UNPROCESSABLE_ENTITY.into_response())
}
async fn expand(Shared(a): Shared<App>, h: HeaderMap, Json(q): Json<Value>) -> Response {
    if !local(&h) {
        return StatusCode::FORBIDDEN.into_response();
    }
    if let Ok(mut map) = a.blocks.lock() {
        map.retain(|_, (end, _)| *end > now());
        if let Some(d) = q["digest"].as_str()
            && let Some((_, s)) = map.get(d)
            && q["id"] == d[..8]
        {
            return Json(json!({"payload":s})).into_response();
        }
    }
    StatusCode::NOT_FOUND.into_response()
}
/// Builds the provider address for a request. The host comes from this list or the owner's
/// settings. The caller only supplies the path and query, so a request can never pick a host.
fn upstream(uri: &Uri) -> Res<reqwest::Url> {
    if uri.scheme().is_some() || uri.authority().is_some() {
        return Err(Error::Policy.into());
    }
    let (base, key) = match uri.path() {
        "/v1/chat/completions" | "/v1/responses" | "/v1/embeddings" => {
            ("https://api.openai.com", "CTP_OPENAI_UPSTREAM")
        }
        "/v1/messages" => ("https://api.anthropic.com", "CTP_ANTHROPIC_UPSTREAM"),
        "/api/chat" | "/api/generate" => ("http://127.0.0.1:11434", "CTP_OLLAMA_UPSTREAM"),
        x if x.starts_with("/v1beta/models/") || x.starts_with("/v1/models/") => (
            "https://generativelanguage.googleapis.com",
            "CTP_GEMINI_UPSTREAM",
        ),
        _ => return Err(Error::Policy.into()),
    };
    let base = std::env::var(key).unwrap_or_else(|_| base.to_string());
    let mut url = reqwest::Url::parse(&base)?;
    if url.scheme() != "https" && !(url.scheme() == "http" && url.host_str() == Some("127.0.0.1")) {
        return Err(Error::Policy.into());
    }
    let path = format!("{}{}", url.path().trim_end_matches('/'), uri.path());
    url.set_path(&path);
    // The parser resolves "..", "%2e%2e" and backslashes, which could lead out of the allowed paths.
    if url.path() != path {
        return Err(Error::Policy.into());
    }
    url.set_query(uri.query());
    Ok(url)
}
fn outgoing(a: &App, st: &mut State, v: &mut Value, key: &str, masks: &mut usize) -> Res<()> {
    match v {
        Value::String(s) => {
            let mode = if matches!(
                key,
                "text" | "content" | "prompt" | "system" | "instructions" | "input"
            ) {
                Mode::Pipe
            } else {
                Mode::Shield
            };
            let e = a.cfg.engine.transform(s, mode, st, now())?;
            *masks += e.stats.masked_count;
            remember(a, st, &e)?;
            *s = e.payload
        }
        Value::Array(arr) => {
            for item in arr {
                outgoing(a, st, item, key, masks)?
            }
        }
        Value::Object(map) => {
            for (k, val) in map {
                if a.cfg
                    .engine
                    .transform(k, Mode::Shield, st, now())?
                    .stats
                    .masked_count
                    > 0
                {
                    return Err(Error::Policy.into());
                }
                outgoing(a, st, val, k, masks)?
            }
        }
        _ => {}
    }
    Ok(())
}
fn body_receipt(cfg: &Config, x: &str, y: String, n: usize, start: Instant) -> Res<Envelope> {
    let mut e = cfg
        .engine
        .transform("", Mode::Pipe, &mut cfg.engine.state(now()), now())?;
    let s = &mut e.stats;
    s.content_type = "json".into();
    s.masked_count = n;
    s.input_bytes = x.len();
    s.output_bytes = y.len();
    s.est_tokens_in = tokens::estimate(x);
    s.est_tokens_out = tokens::estimate(&y);
    s.savings_pct = (100 * (s.est_tokens_in as i64 - s.est_tokens_out as i64))
        .checked_div(s.est_tokens_in as i64)
        .unwrap_or(0);
    let limit = cfg.engine.policy().pack.max_tokens;
    if cfg.engine.policy().fail_closed && limit != 0 && s.est_tokens_out > limit {
        return Err(Error::Policy.into());
    }
    e.receipt = Receipt::new(
        Mode::Pipe,
        x,
        &y,
        (&cfg.engine.policy().id, &cfg.engine.policy_hash),
        s,
        &[],
        &e.receipt.timestamp_rfc3339,
    )?;
    e.payload = y;
    cfg.finish(&mut e, start)?;
    Ok(e)
}
type Streams = BTreeMap<String, Decoder>;
fn response_text(
    v: &mut Value,
    st: &mut State,
    streams: &mut Streams,
    path: &str,
    eof: bool,
) -> Res<()> {
    match v {
        Value::Object(m) => {
            let i = m
                .get("index")
                .or_else(|| m.get("output_index"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            for (k, x) in m {
                if matches!(
                    k.as_str(),
                    "tool_calls"
                        | "functionCall"
                        | "function_call"
                        | "arguments"
                        | "input"
                        | "tool_use"
                        | "args"
                ) {
                    continue;
                }
                let field = format!("{path}/{i}/{k}");
                if let Value::String(s) = x
                    && matches!(
                        k.as_str(),
                        "content"
                            | "text"
                            | "delta"
                            | "response"
                            | "output_text"
                            | "refusal"
                            | "thinking"
                    )
                {
                    *s = streams.entry(field).or_default().push(
                        &mut st.vault,
                        s.as_bytes(),
                        eof,
                        now(),
                    )?
                } else {
                    response_text(x, st, streams, &field, eof)?
                }
            }
        }
        Value::Array(items) => {
            for (i, x) in items.iter_mut().enumerate() {
                let j = x.get("index").and_then(Value::as_u64).unwrap_or(i as u64);
                response_text(x, st, streams, &format!("{path}/{j}"), eof)?
            }
        }
        _ => {}
    }
    Ok(())
}
fn streaming(up: reqwest::Response, mut st: State, sse: bool) -> Body {
    let stream = async_stream::stream! {
    let mut input=up.bytes_stream();let mut buf=Vec::new();let mut streams=Streams::new();
    while let Some(Ok(chunk))=input.next().await{
    buf.extend_from_slice(&chunk);if buf.len()>ctp_core::MAX{break}
    let mut pos=0;
    while let Some(index)=buf[pos..].iter().position(|b|*b==b'\n'){
    let end=pos+index+1;let Ok(line)=std::str::from_utf8(&buf[pos..end])else{return};pos=end;
    let (prefix,data)=if sse{if let Some(x)=line.strip_prefix("data:"){("data: ",x.trim())}else{yield Ok::<_,io::Error>(Bytes::copy_from_slice(line.as_bytes()));continue}}else{("",line.trim())};
    if data=="[DONE]"||data.is_empty(){yield Ok(Bytes::copy_from_slice(line.as_bytes()));continue}
    let Ok(mut v)=serde_json::from_str::<Value>(data)else{return};
    let eof=v["done"]==true||v["choices"][0]["finish_reason"].is_string();
    if response_text(&mut v,&mut st,&mut streams,"",eof).is_err(){return}
    yield Ok(Bytes::from(format!("{prefix}{v}\n")));
    }
    buf.drain(..pos);
    }
    };
    Body::from_stream(stream)
}
async fn forward(Shared(a): Shared<App>, h: HeaderMap, uri: Uri, b: Bytes) -> Response {
    if !local(&h) {
        return StatusCode::FORBIDDEN.into_response();
    }
    match process(a, h, uri, b).await {
        Ok(r) => r,
        Err(err) => match err.downcast_ref::<Error>() {
            Some(Error::Policy) => StatusCode::UNPROCESSABLE_ENTITY.into_response(),
            Some(Error::Wire) => StatusCode::BAD_REQUEST.into_response(),
            _ => StatusCode::BAD_GATEWAY.into_response(),
        },
    }
}
async fn process(a: App, h: HeaderMap, uri: Uri, b: Bytes) -> Res<Response> {
    let url = upstream(&uri)?;
    let start = Instant::now();
    let x = std::str::from_utf8(&b).map_err(|_| Error::Wire)?;
    let mut data: Value = serde_json::from_str(x).map_err(|_| Error::Wire)?;
    if !data.is_object() {
        return Err(Error::Wire.into());
    }
    let mut st = a.cfg.engine.state(now());
    let mut n = 0;
    outgoing(&a, &mut st, &mut data, "", &mut n)?;
    let e = body_receipt(&a.cfg, x, serde_json::to_string(&data)?, n, start)?;
    let mut req = a
        .client
        .post(url)
        .header("content-type", "application/json");
    let permitted: &[&str] = if uri.path() == "/v1/messages" {
        &[
            "x-api-key",
            "anthropic-version",
            "anthropic-beta",
            "authorization",
        ]
    } else if uri.path().contains("/models/") {
        &["x-goog-api-key", "authorization"]
    } else {
        &["authorization", "openai-organization", "openai-project"]
    };
    for k in permitted {
        if let Some(value) = h.get(*k) {
            req = req.header(*k, value)
        }
    }
    let up = req.body(e.payload).send().await?;
    let s = &e.stats;
    let r = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&e.receipt)?);
    if let Ok(mut sum) = a.summary.lock() {
        sum.saved += s.est_tokens_in.saturating_sub(s.est_tokens_out);
        sum.masks += n;
        sum.us += s.latency_us;
        sum.last = e.receipt.hash_out.clone()
    }
    let mime = up
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/json")
        .to_owned();
    let response = Response::builder()
        .status(up.status())
        .header("content-type", &mime)
        .header("cache-control", "no-store")
        .header("x-ctp-version", "1.0")
        .header("x-ctp-mode", "pack+shield")
        .header("x-ctp-receipt", r)
        .header(
            "x-ctp-stats",
            format!(
                "in={};out={};masked={n};ms={:.3}",
                s.input_bytes,
                s.output_bytes,
                s.latency_us as f64 / 1000.
            ),
        );
    let body = if mime.contains("text/event-stream") || mime.contains("ndjson") {
        streaming(up, st, mime.contains("text/event-stream"))
    } else {
        let mut stream = up.bytes_stream();
        let mut body = Vec::new();
        while let Some(part) = stream.next().await {
            body.extend_from_slice(&part?);
            if body.len() > ctp_core::MAX {
                return Err(Error::Limit.into());
            }
        }
        let mut v: Value = serde_json::from_slice(&body)?;
        response_text(&mut v, &mut st, &mut Streams::new(), "", true)?;
        Body::from(serde_json::to_vec(&v)?)
    };
    Ok(response.body(body)?)
}
pub async fn wrap(cfg: Arc<Config>, cmd: &[String], quiet: bool, json: bool) -> Res<u8> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", listener.local_addr()?);
    let summary = Arc::new(Mutex::new(Summary::default()));
    let router = app(cfg.clone(), false, false, summary.clone())?;
    let task = tokio::spawn(async move { axum::serve(listener, router).await });
    let status = tokio::process::Command::new(&cmd[0])
        .args(&cmd[1..])
        .env("OPENAI_BASE_URL", format!("{base}/v1"))
        .env("ANTHROPIC_BASE_URL", &base)
        .env("GEMINI_API_BASE", &base)
        .env("GOOGLE_GEMINI_BASE_URL", &base)
        .env("OLLAMA_HOST", &base)
        .kill_on_drop(true)
        .status()
        .await?;
    task.abort();
    let sum = summary.lock().map_err(|_| Error::Missing)?;
    let verified = if sum.last.is_empty() {
        "none"
    } else if cfg.key.is_some() {
        "verified"
    } else {
        "unsigned"
    };
    if !quiet {
        if json {
            eprintln!(
                "{}",
                json!({"tokens_saved":sum.saved,"masked":sum.masks,"latency_us":sum.us,"receipt":verified,"hash_out":sum.last})
            )
        } else {
            eprintln!(
                "Tokens saved {} | Secrets masked {} | Latency {:.3} ms | Receipt {verified}",
                sum.saved,
                sum.masks,
                sum.us as f64 / 1000.
            )
        }
    }
    Ok(status.code().unwrap_or(1) as u8)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sent(target: &str) -> Option<String> {
        upstream(&target.parse().ok()?).ok().map(String::from)
    }
    #[test]
    fn requests_only_reach_the_listed_provider_paths() {
        for (target, url) in [
            ("/v1/responses", "https://api.openai.com/v1/responses"),
            (
                "/v1/messages?beta=true",
                "https://api.anthropic.com/v1/messages?beta=true",
            ),
            (
                "/v1beta/models/gemini-2.5-pro:streamGenerateContent?alt=sse&x=a%20b",
                "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-pro:streamGenerateContent?alt=sse&x=a%20b",
            ),
            (
                "/v1/models/gemini%3AgenerateContent",
                "https://generativelanguage.googleapis.com/v1/models/gemini%3AgenerateContent",
            ),
            ("/api/chat", "http://127.0.0.1:11434/api/chat"),
        ] {
            assert_eq!(sent(target).as_deref(), Some(url));
        }
        for target in [
            "/other",
            "/v1/chat/completions/../../admin",
            "/v1beta/models/../../admin",
            "/v1beta/models/%2e%2e/%2E%2E/admin",
            "/v1beta/models/x/.%2e/admin",
            "/v1beta/models/x/..\\..\\admin",
            "//evil.example/v1/chat/completions",
            "http://evil.example/v1/chat/completions",
            "http://user@evil.example/v1/models/x",
        ] {
            assert_eq!(sent(target), None, "{target}");
        }
    }
}
