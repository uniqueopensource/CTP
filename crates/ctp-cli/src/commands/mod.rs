use super::*;
fn transform(args: &Args, cfg: &Config, t: &Transform, mode: Mode) -> Res<()> {
    let x = Zeroizing::new(read(&t.file)?);
    let now = now();
    let start = Instant::now();
    let mut st = cfg.engine.state(now);
    let mut e = cfg.engine.transform(&x, mode, &mut st, now)?;
    cfg.finish(&mut e, start)?;
    let id = if t.no_store {
        None
    } else {
        Some(disk::save(&e, &st)?)
    };
    if let Some(p) = &t.receipt {
        disk::write_private(p, &serde_json::to_vec_pretty(&e.receipt)?, false)?
    }
    if !args.quiet {
        let s = &e.stats;
        if args.json {
            eprintln!(
                "{}",
                json!({"session":id,"exact":t.exact.then(||json!({"cl100k":[tokens::exact(&x,false),tokens::exact(&e.payload,false)],"o200k":[tokens::exact(&x,true),tokens::exact(&e.payload,true)]}))})
            )
        } else {
            eprintln!(
                "{}% saved | {} masked | {} us | Session {}",
                s.savings_pct,
                s.masked_count,
                s.latency_us,
                id.as_deref().unwrap_or("ephemeral")
            );
            if t.exact {
                eprintln!(
                    "cl100k {} to {} | o200k {} to {}",
                    tokens::exact(&x, false),
                    tokens::exact(&e.payload, false),
                    tokens::exact(&x, true),
                    tokens::exact(&e.payload, true)
                )
            }
        }
        if cfg.engine.policy().pack.max_tokens > 0
            && s.est_tokens_out > cfg.engine.policy().pack.max_tokens
        {
            eprintln!("ctp: token budget exceeded")
        }
    }
    if args.json || t.cbor {
        write(&t.output, &e.encode(t.cbor)?)
    } else {
        write(&t.output, e.payload.as_bytes())
    }
}
fn restore(args: &Args, t: &Restore, unshield: bool) -> Res<()> {
    let data = read_bytes(&t.file)?;
    let supplied = if t.cbor || data.starts_with(b"{\"ctp_version\"") {
        Some(Envelope::decode(&data, t.cbor)?)
    } else {
        None
    };
    let x = if let Some(e) = &supplied {
        e.payload.as_str()
    } else {
        std::str::from_utf8(&data)?
    };
    if unshield && t.session.is_none() {
        return Err(Error::Missing.into());
    }
    let (e, mut st) = disk::load(t.session.as_deref(), &sha(x), supplied.as_ref())?;
    if supplied.as_ref().is_some_and(|env| env != &e) {
        return Err(Error::Integrity.into());
    }
    if t.session.is_none() && supplied.is_none() && matches!(e.mode, Mode::Shield | Mode::Pipe) {
        return Err(Error::Missing.into());
    }
    let out = if let Some(id) = &t.reference {
        let p = e
            .pointers
            .iter()
            .find(|p| p.id == id.trim_start_matches("@ref:"))
            .ok_or(Error::Missing)?;
        st.store.get(&p.digest)?.to_owned()
    } else if unshield {
        st.vault.restore(x, now())?
    } else if x == e.payload {
        st.restore(&e, now())?
    } else {
        return Err(Error::Integrity.into());
    };
    if args.json {
        write(&t.output, &serde_json::to_vec(&json!({"payload":out}))?)
    } else {
        write(&t.output, out.as_bytes())
    }
}
fn verify(v: &Verify) -> Res<Value> {
    let b = read_bytes(&v.file)?;
    let r: Receipt = serde_json::from_slice(&b).map_err(|_| Error::Integrity)?;
    let key = v.pubkey.as_deref().map(read_key).transpose()?;
    let a = v.input.as_deref().map(read).transpose()?;
    let b = v.output.as_deref().map(read).transpose()?;
    r.verify(key.as_ref(), a.as_deref(), b.as_deref())?;
    Ok(
        json!({"valid":true,"signed":key.is_some(),"input_checked":a.is_some(),"output_checked":b.is_some()}),
    )
}
fn init() -> Res<Value> {
    if Path::new("ctp.toml").exists() {
        return Err(Error::Policy.into());
    }
    let dir = disk::home()?;
    let privpath = dir.join("signing.key");
    let pubpath = dir.join("signing.pub");
    if !privpath.exists() {
        let seed = Zeroizing::new(disk::random::<32>()?);
        disk::write_private(
            &privpath,
            Zeroizing::new(hex::encode(*seed)).as_bytes(),
            false,
        )?
    }
    let pk = ed25519_dalek::SigningKey::from_bytes(&read_key(&privpath)?).verifying_key();
    if !pubpath.exists() {
        disk::write_private(&pubpath, hex::encode(pk.as_bytes()).as_bytes(), false)?
    }
    if read_key(&pubpath)? != pk.to_bytes() {
        return Err(Error::Integrity.into());
    }
    let text = format!(
        "id = 'local.1'\nfail_closed = true\n[pack]\nmin_bytes = 256\nmax_tokens = 0\n[shield]\nttl_secs = 1800\n[receipt]\nsigning_key = {}\naudit = {}\n",
        json!(privpath),
        json!(dir.join("audit.ndjson"))
    );
    disk::write_private(Path::new("ctp.toml"), text.as_bytes(), false)?;
    Ok(json!({"policy":"ctp.toml","public_key":pubpath}))
}
pub async fn run(a: &Args) -> Res<u8> {
    let cfg = Arc::new(Config::load(&a.policy)?);
    let value = match &a.cmd {
        Cmd::Pack(t) | Cmd::Shield(t) | Cmd::Pipe(t) => {
            let mode = match a.cmd {
                Cmd::Pack(_) => Mode::Pack,
                Cmd::Shield(_) => Mode::Shield,
                _ => Mode::Pipe,
            };
            transform(a, &cfg, t, mode)?;
            return Ok(0);
        }
        Cmd::Unpack(t) | Cmd::Unshield(t) => {
            restore(a, t, matches!(a.cmd, Cmd::Unshield(_)))?;
            return Ok(0);
        }
        Cmd::Verify(v)
        | Cmd::Receipt {
            action: Sub::Verify(v),
        } => verify(v)?,
        Cmd::Init => init()?,
        Cmd::Stats { live: false } => disk::stats()?,
        Cmd::Stats { live: true } => {
            tui::live()?;
            return Ok(0);
        }
        Cmd::Doctor => {
            json!({"version":env!("CARGO_PKG_VERSION"),"native":std::env::consts::ARCH,"wasm_build_targets":["wasm32-unknown-unknown","wasm32-wasip1"],"policy_valid":true,"signing":cfg.key.is_some(),"port_7700_free":std::net::TcpListener::bind("127.0.0.1:7700").is_ok(),"local_store":disk::stats().is_ok()})
        }
        Cmd::Bench { rounds } => {
            let r = ctp_bench::run(*rounds).map_err(|_| Error::Integrity)?;
            if !a.json {
                print!("{}", ctp_bench::markdown(&r));
                return Ok(0);
            }
            r
        }
        Cmd::Diff { before, after } => {
            let calc = |p: &str| -> Res<Value> {
                let x = read(p)?;
                let n = now();
                let y = cfg
                    .engine
                    .transform(&x, Mode::Shield, &mut cfg.engine.state(n), n)?;
                Ok(
                    json!({"bytes":x.len(),"cl100k":tokens::exact(&x,false),"o200k":tokens::exact(&x,true),"detections":y.stats.masked_count}),
                )
            };
            let (x, y) = (calc(before)?, calc(after)?);
            let saved =
                x["cl100k"].as_i64().unwrap_or_default() - y["cl100k"].as_i64().unwrap_or_default();
            if !a.json {
                println!("Metric\tBefore\tAfter");
                for k in ["bytes", "cl100k", "o200k", "detections"] {
                    println!("{k}\t{}\t{}", x[k], y[k])
                }
                println!("Tokens saved {saved}");
                return Ok(0);
            }
            json!({"before":x,"after":y,"tokens_saved":saved})
        }
        Cmd::Proxy { port } => {
            proxy::serve(cfg, *port, false, false).await?;
            return Ok(0);
        }
        Cmd::Mcp {
            port,
            allow_unshield,
        } => {
            if let Some(p) = port {
                proxy::serve(cfg, *p, true, *allow_unshield).await?
            } else {
                mcp_server::stdio(cfg, *allow_unshield)?
            }
            return Ok(0);
        }
        Cmd::Wrap { command } => return proxy::wrap(cfg, command, a.quiet, a.json).await,
        Cmd::McpWrap { command } => return mcp_wrap::run(cfg, command),
    };
    if !a.quiet || a.json {
        println!(
            "{}",
            if a.json {
                value.to_string()
            } else {
                serde_json::to_string_pretty(&value)?
            }
        )
    }
    Ok(0)
}
