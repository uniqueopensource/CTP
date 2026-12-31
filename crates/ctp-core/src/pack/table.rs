use crate::detect::cells;
use std::collections::BTreeMap;
pub fn summarize(s: &str) -> String {
    let lines: Vec<_> = s.lines().collect();
    if lines.len() < 9 {
        return super::text::edges(s);
    }
    let sep = if cells(lines[0], '\t').nth(1).is_some() {
        '\t'
    } else if cells(lines[0], '|').nth(1).is_some() {
        '|'
    } else {
        ','
    };
    let mut counts = BTreeMap::new();
    for line in &lines[1..] {
        for cell in cells(line, sep) {
            if cell.len() > 4 {
                *counts.entry(cell.trim()).or_insert(0) += 1
            }
        }
    }
    let mut dict = BTreeMap::new();
    let mut out = format!("{} rows\n{}\n", lines.len() - 1, lines[0].trim());
    for (i, (key, _)) in counts.iter().filter(|(_, n)| **n > 4).take(8).enumerate() {
        let tag = format!("${}", i);
        out.push_str(&format!("{tag}={key}\n"));
        dict.insert(*key, tag);
    }
    for line in lines
        .iter()
        .skip(1)
        .take(3)
        .chain(lines.iter().rev().take(2).rev())
    {
        out.push_str(
            &cells(line, sep)
                .map(|k| dict.get(k.trim()).map_or(k.trim(), String::as_str))
                .collect::<Vec<_>>()
                .join("|"),
        );
        out.push('\n')
    }
    out
}
