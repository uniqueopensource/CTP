use ctp_core::{Engine, Mode, tokens};
use flate2::read::GzDecoder;
use serde_json::{Value, json};
use std::{io::Read, time::Instant};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ITEMS: [(&str, &[u8]); 7] = [
    ("json", include_bytes!("../fixtures/metadata.gz")),
    ("logs", include_bytes!("../fixtures/logs.gz")),
    ("html", include_bytes!("../fixtures/html.gz")),
    ("table", include_bytes!("../fixtures/table.gz")),
    ("rust", include_bytes!("../fixtures/rust.gz")),
    ("typescript", include_bytes!("../fixtures/typescript.gz")),
    ("python", include_bytes!("../fixtures/python.gz")),
];
fn peak() -> Option<f64> {
    let data = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = data.lines().find(|s| s.starts_with("VmHWM:"))?;
    Some(line.split_whitespace().nth(1)?.parse::<f64>().ok()? / 1024.)
}
fn score() -> Result<Value> {
    let e = Engine::new("")?;
    let (mut tp, mut fp, mut tn, mut missed) = (0, 0, 0, 0);
    for line in include_str!("../fixtures/privacy.tsv").lines() {
        let (expected, x) = line.split_once('\t').ok_or("fixture label")?;
        let y = e.transform(x, Mode::Shield, &mut e.state(0), 0)?;
        match (
            expected == "1",
            y.stats.masked_count > 0 && !y.payload.contains(x),
        ) {
            (true, true) => tp += 1,
            (true, false) => missed += 1,
            (false, true) => fp += 1,
            (false, false) => tn += 1,
        }
    }
    Ok(
        json!({"unit":"line","tp":tp,"fp":fp,"tn":tn,"fn":missed,"precision":tp as f64/(tp+fp)as f64,"recall":tp as f64/(tp+missed)as f64,"fpr":fp as f64/(tn+fp)as f64}),
    )
}
pub fn run(rounds: usize) -> Result<Value> {
    let rounds = rounds.clamp(1, 1000);
    let mut rows = vec![];
    for (kind, gz) in ITEMS {
        let mut x = String::new();
        GzDecoder::new(gz).read_to_string(&mut x)?;
        let e = Engine::new(&format!("[pack]\ncontent_type='{kind}'"))?;
        let input = tokens::exact(&x, false);
        let mut times = vec![];
        let mut output = 0;
        for i in 0..=rounds {
            let mut st = e.state(1);
            let start = Instant::now();
            let y = e.transform(&x, Mode::Pack, &mut st, 1)?;
            let ms = start.elapsed().as_secs_f64() * 1000.;
            if st.restore(&y, 1)? != x {
                return Err("round trip failed".into());
            }
            if i == 0 {
                output = tokens::exact(&y.payload, false)
            } else {
                times.push(ms)
            }
        }
        times.sort_by(f64::total_cmp);
        let q = |p: usize| times[(rounds * p).div_ceil(100) - 1];
        rows.push(json!({"kind":kind,"bytes":x.len(),"input":input,"output":output,"saved":100.*(1.-output as f64/input as f64),"fidelity":100.0,"p50":q(50),"p95":q(95),"p99":q(99),"process_peak_mib":peak()}));
    }
    Ok(
        json!({"rounds":rounds,"platform":std::env::consts::ARCH,"os":std::env::consts::OS,"tokenizer":"cl100k_base","rows":rows,"shield":score()?}),
    )
}
pub fn markdown(v: &Value) -> String {
    let mut out = String::from(
        "| Fixture | Tokens in | Tokens out | Saved | Restored | p50 ms | p95 ms | p99 ms | Peak MiB |\n| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    let fmt = |n: &Value| {
        n.as_f64()
            .map_or_else(|| "n/a".into(), |x| format!("{x:.2}"))
    };
    if let Some(rows) = v["rows"].as_array() {
        for row in rows {
            out.push_str(&format!(
                "| {} | {} | {} | {}% | 100% | {} | {} | {} | {} |\n",
                row["kind"].as_str().unwrap_or_default(),
                row["input"],
                row["output"],
                fmt(&row["saved"]),
                fmt(&row["p50"]),
                fmt(&row["p95"]),
                fmt(&row["p99"]),
                fmt(&row["process_peak_mib"])
            ))
        }
    }
    let s = &v["shield"];
    out.push_str(&format!(
        "\nShield line precision {}, recall {}, false positive rate {}.\n",
        fmt(&s["precision"]),
        fmt(&s["recall"]),
        fmt(&s["fpr"])
    ));
    out
}
