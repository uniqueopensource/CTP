mod commands;
mod mcp_server;
mod mcp_wrap;
mod proxy;
mod store_sqlite;
mod tui;
use clap::{Parser, Subcommand};
use ctp_core::{Engine, Envelope, Error, Mode, Receipt, State, Store, receipt::sha, tokens};
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::Instant,
};
use store_sqlite as disk;
use zeroize::Zeroizing;
type Res<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
fn now() -> u64 {
    time::OffsetDateTime::now_utc().unix_timestamp() as u64
}
#[derive(Parser)]
#[command(
    name = "ctp",
    version,
    about = "Local context packing, masking and receipts"
)]
struct Args {
    #[arg(long, global = true)]
    json: bool,
    #[arg(long, short, global = true)]
    quiet: bool,
    #[arg(long, global = true)]
    policy: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}
#[derive(clap::Args)]
struct Transform {
    #[arg(default_value = "-")]
    file: String,
    #[arg(short = 'o', long)]
    output: Option<PathBuf>,
    #[arg(long)]
    receipt: Option<PathBuf>,
    #[arg(long)]
    cbor: bool,
    #[arg(long)]
    no_store: bool,
    #[arg(long)]
    exact: bool,
}
#[derive(clap::Args)]
struct Restore {
    #[arg(default_value = "-")]
    file: String,
    #[arg(short = 'o', long)]
    output: Option<PathBuf>,
    #[arg(long)]
    session: Option<String>,
    #[arg(long)]
    reference: Option<String>,
    #[arg(long)]
    cbor: bool,
}
#[derive(clap::Args)]
struct Verify {
    file: String,
    #[arg(long)]
    input: Option<String>,
    #[arg(long)]
    output: Option<String>,
    #[arg(long)]
    pubkey: Option<PathBuf>,
}
#[derive(Subcommand)]
enum Sub {
    Verify(Verify),
}
#[derive(Subcommand)]
enum Cmd {
    Pack(Transform),
    Shield(Transform),
    Pipe(Transform),
    Unpack(Restore),
    Unshield(Restore),
    Proxy {
        #[arg(long, default_value_t = 7700)]
        port: u16,
    },
    Wrap {
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    Mcp {
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        allow_unshield: bool,
    },
    McpWrap {
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    Verify(Verify),
    Receipt {
        #[command(subcommand)]
        action: Sub,
    },
    Diff {
        before: String,
        after: String,
    },
    Bench {
        #[arg(long, default_value_t = 100)]
        rounds: usize,
    },
    Init,
    Doctor,
    Stats {
        #[arg(long)]
        live: bool,
    },
}
struct Config {
    engine: Engine,
    key: Option<Zeroizing<[u8; 32]>>,
}
fn read_key(path: &Path) -> Res<[u8; 32]> {
    let s = Zeroizing::new(fs::read_to_string(path)?);
    let mut k = [0; 32];
    hex::decode_to_slice(s.trim(), &mut k).map_err(|_| Error::Integrity)?;
    Ok(k)
}
impl Config {
    fn load(policy: &Option<PathBuf>) -> Res<Self> {
        let text = match policy {
            Some(p) => fs::read_to_string(p)?,
            None => String::new(),
        };
        let engine = Engine::new(&text)?;
        let path = &engine.policy().receipt.signing_key;
        let key = if path.is_empty() {
            None
        } else {
            Some(Zeroizing::new(read_key(Path::new(path))?))
        };
        Ok(Self { engine, key })
    }
    fn finish(&self, e: &mut Envelope, start: Instant) -> Res<()> {
        if let Some(k) = &self.key {
            e.receipt.sign(k)?;
            let pk = ed25519_dalek::SigningKey::from_bytes(k)
                .verifying_key()
                .to_bytes();
            e.receipt.verify(Some(&pk), None, None)?
        }
        e.stats.latency_us = start.elapsed().as_micros() as u64;
        disk::log(e, self)
    }
}
fn read_bytes(p: &str) -> Res<Vec<u8>> {
    let r: Box<dyn Read> = if p == "-" {
        Box::new(io::stdin())
    } else {
        Box::new(fs::File::open(p)?)
    };
    let mut v = vec![];
    r.take((ctp_core::MAX * 8 + 1) as u64).read_to_end(&mut v)?;
    if v.len() > ctp_core::MAX * 8 {
        return Err(Error::Limit.into());
    }
    Ok(v)
}
fn read(p: &str) -> Res<String> {
    Ok(String::from_utf8(read_bytes(p)?)?)
}
fn write(path: &Option<PathBuf>, s: &[u8]) -> Res<()> {
    if let Some(p) = path {
        disk::write_private(p, s, false)?
    } else {
        io::stdout().write_all(s)?
    }
    Ok(())
}
#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> std::process::ExitCode {
    let args = Args::parse();
    match commands::run(&args).await {
        Ok(code) => std::process::ExitCode::from(code),
        Err(err) => {
            let (code, why) = match err.downcast_ref::<Error>() {
                Some(Error::Policy) => (2, "policy blocked"),
                Some(Error::Integrity) => (3, "invalid receipt or block"),
                Some(Error::Missing) => (1, "missing, ambiguous or expired session"),
                _ => (
                    1,
                    "operation failed, check input, policy and file permissions",
                ),
            };
            if !args.quiet {
                if args.json {
                    eprintln!("{}", json!({"error":why,"code":code}))
                } else {
                    eprintln!("ctp: {why}")
                }
            }
            std::process::ExitCode::from(code)
        }
    }
}
