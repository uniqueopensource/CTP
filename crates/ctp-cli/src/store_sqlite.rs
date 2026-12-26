use super::*;
use ring::{
    aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey},
    rand::{SecureRandom, SystemRandom},
};
use rusqlite::{Connection, params};
use std::{fs::OpenOptions, io::Write};
use zeroize::Zeroizing;
pub fn random<const N: usize>() -> Res<[u8; N]> {
    let mut buf = [0; N];
    SystemRandom::new()
        .fill(&mut buf)
        .map_err(|_| Error::Missing)?;
    Ok(buf)
}
pub fn write_private(p: &Path, data: &[u8], append: bool) -> Res<()> {
    let mut o = OpenOptions::new();
    o.write(true)
        .append(append)
        .create(append)
        .create_new(!append);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(p)?.write_all(data)?;
    Ok(())
}
pub fn home() -> Res<PathBuf> {
    let dir = std::env::var_os("CTP_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(|s| PathBuf::from(s).join(".ctp"))
        })
        .ok_or(Error::Missing)?;
    if !dir.exists() {
        let mut b = fs::DirBuilder::new();
        b.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            b.mode(0o700);
        }
        b.create(&dir)?
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if dir.symlink_metadata()?.permissions().mode() & 0o077 != 0 {
            return Err(Error::Policy.into());
        }
    }
    Ok(dir)
}
fn db() -> Res<Connection> {
    let c = Connection::open(home()?.join("store.sqlite"))?;
    c.busy_timeout(std::time::Duration::from_secs(5))?;
    c.execute_batch("CREATE TABLE IF NOT EXISTS sessions(id TEXT PRIMARY KEY, hash TEXT, expires INTEGER, data BLOB); CREATE INDEX IF NOT EXISTS idx ON sessions(hash); CREATE TABLE IF NOT EXISTS lookup(wire TEXT PRIMARY KEY,id TEXT);CREATE TABLE IF NOT EXISTS totals(id INTEGER PRIMARY KEY, requests INTEGER, saved INTEGER, masked INTEGER, micros INTEGER); INSERT OR IGNORE INTO totals VALUES(1,0,0,0,0);")?;
    c.execute("DELETE FROM sessions WHERE expires<=?1", [now()])?;
    c.execute(
        "DELETE FROM lookup WHERE id NOT IN (SELECT id FROM sessions)",
        [],
    )?;
    Ok(c)
}
fn cipher() -> Res<LessSafeKey> {
    let path = home()?.join("storage.key");
    if !path.exists() {
        let seed = Zeroizing::new(random::<32>()?);
        if let Err(e) = write_private(&path, seed.as_ref(), false)
            && !path.exists()
        {
            return Err(e);
        }
    }
    let key = Zeroizing::new(fs::read(path)?);
    Ok(LessSafeKey::new(
        UnboundKey::new(&AES_256_GCM, &key).map_err(|_| Error::Missing)?,
    ))
}
pub fn save(e: &Envelope, state: &State) -> Res<String> {
    let id = hex::encode(random::<16>()?);
    let mut buf = Zeroizing::new(serde_json::to_vec(&(e, state))?);
    let nonce = random::<12>()?;
    cipher()?
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(id.as_bytes()),
            &mut *buf,
        )
        .map_err(|_| Error::Integrity)?;
    buf.extend_from_slice(&nonce);
    db()?.execute(
        "INSERT INTO sessions VALUES(?1,?2,?3,?4)",
        params![
            id,
            e.receipt.hash_out,
            state.vault.expires_at,
            buf.as_slice()
        ],
    )?;
    db()?.execute(
        "INSERT OR REPLACE INTO lookup(wire,id) VALUES(?1,?2)",
        params![sha(e.encode(false)?), id],
    )?;
    Ok(id)
}
pub fn load(id: Option<&str>, hash: &str, supplied: Option<&Envelope>) -> Res<(Envelope, State)> {
    let conn = db()?;
    let by_wire: Option<String> = if id.is_none()
        && let Some(e) = supplied
    {
        Some(
            conn.query_row(
                "SELECT id FROM lookup WHERE wire=?1",
                [sha(e.encode(false)?)],
                |r| r.get(0),
            )
            .map_err(|_| Error::Integrity)?,
        )
    } else {
        None
    };
    let id = id.or(by_wire.as_deref());
    let mut q=conn.prepare("SELECT id,data FROM sessions WHERE CASE WHEN ?1 IS NULL THEN hash=?2 ELSE id=?1 END LIMIT 2")?;
    let mut rows = q.query(params![id, hash])?;
    let row = rows.next()?.ok_or(Error::Missing)?;
    let name: String = row.get(0)?;
    let mut data = Zeroizing::new(row.get::<_, Vec<u8>>(1)?);
    if rows.next()?.is_some() {
        return Err(Error::Missing.into());
    }
    let n = data.len().checked_sub(12).ok_or(Error::Integrity)?;
    let nonce = Nonce::try_assume_unique_for_key(&data[n..]).map_err(|_| Error::Integrity)?;
    let plain = cipher()?
        .open_in_place(nonce, Aad::from(name.as_bytes()), &mut data[..n])
        .map_err(|_| Error::Integrity)?;
    let (e, mut st): (Envelope, State) =
        serde_json::from_slice(plain).map_err(|_| Error::Integrity)?;
    st.vault.check(now())?;
    Ok((e, st))
}
pub fn log(e: &Envelope, cfg: &Config) -> Res<()> {
    let s = &e.stats;
    db()?.execute("UPDATE totals SET requests=requests+1,saved=saved+?1,masked=masked+?2,micros=micros+?3 WHERE id=1",params![s.est_tokens_in.saturating_sub(s.est_tokens_out),s.masked_count,s.latency_us])?;
    let file = &cfg.engine.policy().receipt.audit;
    if !file.is_empty() {
        let mut data = serde_json::to_vec(
            &json!({"hash_in":e.receipt.hash_in,"hash_out":e.receipt.hash_out,"masked":s.masked_count,"timestamp":e.receipt.timestamp_rfc3339,"input_bytes":s.input_bytes,"output_bytes":s.output_bytes}),
        )?;
        data.push(b'\n');
        write_private(Path::new(file), &data, true)?
    }
    Ok(())
}
pub fn stats() -> Res<Value> {
    let (n, s, m, t): (u64, u64, u64, u64) = db()?.query_row(
        "SELECT requests,saved,masked,micros FROM totals WHERE id=1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )?;
    let price = std::env::var("CTP_USD_PER_MILLION")
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(1.);
    Ok(
        json!({"requests":n,"tokens_saved":s,"masked":m,"latency_us":t,"usd_per_million":price,"estimated_usd":price*s as f64/1e6}),
    )
}
