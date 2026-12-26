use super::*;
use std::{
    collections::HashSet,
    io::BufRead,
    process::{Command, Stdio},
    sync::Mutex,
};
fn rewrite(cfg: &Config, st: &mut State, v: &mut Value, field: &str) -> Res<()> {
    match v {
        Value::String(x) if !matches!(field, "type" | "mimeType") => {
            let start = Instant::now();
            let mut e = cfg.engine.transform(
                x,
                if field == "text" {
                    Mode::Pipe
                } else {
                    Mode::Shield
                },
                st,
                now(),
            )?;
            cfg.finish(&mut e, start)?;
            *x = e.payload
        }
        Value::Object(map) => {
            for (k, x) in map {
                rewrite(cfg, st, x, k)?
            }
        }
        Value::Array(a) => {
            for x in a {
                rewrite(cfg, st, x, field)?
            }
        }
        _ => {}
    }
    Ok(())
}
pub fn run(cfg: Arc<Config>, cmd: &[String]) -> Res<u8> {
    let mut child = Command::new(&cmd[0])
        .args(&cmd[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut input = child.stdin.take().ok_or(Error::Missing)?;
    let output = child.stdout.take().ok_or(Error::Missing)?;
    let pending = Arc::new(Mutex::new(HashSet::new()));
    let sent = pending.clone();
    std::thread::spawn(move || {
        for l in io::stdin().lock().lines().map_while(Result::ok) {
            let Ok(q) = serde_json::from_str::<Value>(&l) else {
                break;
            };
            if q["method"] == "tools/call"
                && let Ok(mut p) = sent.lock()
            {
                p.insert(q["id"].to_string());
            }
            if writeln!(input, "{l}").and_then(|_| input.flush()).is_err() {
                break;
            }
        }
    });
    let mut st = cfg.engine.state(now());
    let mut out = io::stdout().lock();
    for line in io::BufReader::new(output).lines() {
        let mut v: Value = serde_json::from_str(&line?)?;
        if pending
            .lock()
            .map_err(|_| Error::Missing)?
            .remove(&v["id"].to_string())
        {
            if st.vault.expires_at <= now() {
                st = cfg.engine.state(now())
            }
            for k in ["error", "result"] {
                if let Some(x) = v.get_mut(k) {
                    rewrite(&cfg, &mut st, x, "")?
                }
            }
        }
        writeln!(out, "{v}")?;
        out.flush()?
    }
    Ok(child.wait()?.code().unwrap_or(1) as u8)
}
