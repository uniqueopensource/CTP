use ctp_core::{Engine, Mode};
use std::io::{BufRead, Read};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let e = Engine::new("")?;
    let mut state = e.state(0);
    for line in std::io::stdin()
        .lock()
        .take((ctp_core::MAX + 1) as u64)
        .lines()
    {
        let x: serde_json::Value = serde_json::from_str(&line?)?;
        let output = match x["mode"].as_str() {
            Some("unpack") => state
                .restore(&serde_json::from_value(x["envelope"].clone())?, 0)?
                .into(),
            Some("unshield") => state
                .vault
                .restore(x["text"].as_str().ok_or("text required")?, 0)?
                .into(),
            _ => serde_json::to_value(e.transform(
                x["text"].as_str().ok_or("text required")?,
                serde_json::from_value::<Mode>(x["mode"].clone())?,
                &mut state,
                0,
            )?)?,
        };
        println!("{output}")
    }
    Ok(())
}
