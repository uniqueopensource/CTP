use super::*;
use std::collections::BTreeMap;
fn summary(s: &str, re: &Regex) -> String {
    let mut groups = BTreeMap::<String, (usize, &str)>::new();
    for l in s.lines() {
        let key = re.replace_all(l, "#").into_owned();
        let entry = groups.entry(key).or_insert((0, l));
        entry.0 += 1
    }
    let mut top: Vec<_> = groups.into_values().collect();
    top.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut summary = String::new();
    for (n, l) in top.iter().take(3) {
        summary.push_str(&format!("x{n} {l}\n"))
    }
    let seconds = |l: &str| -> Option<i64> {
        let t = l
            .split([' ', 'T'])
            .find(|x| x.as_bytes().get(2) == Some(&b':'))?;
        let mut fields = t.get(..8)?.split(':').map(|f| f.parse::<i64>().ok());
        Some(fields.next()?? * 3600 + fields.next()?? * 60 + fields.next()??)
    };
    if let (Some(a), Some(b)) = (
        s.lines().next().and_then(seconds),
        s.lines().last().and_then(seconds),
    ) && b >= a
    {
        summary.push_str(&format!("+{}s ", b - a))
    }
    summary
}
pub(super) fn fold<S: Store>(v: &mut View<S>) -> Result<()> {
    let re = Regex::new(r"(?i)[0-9a-f]{6,}|[0-9]+").map_err(|_| crate::Error::Policy)?;
    let mut start = 0;
    let mut pos = 0;
    let mut trace = false;
    for l in v.src.split_inclusive('\n') {
        if ["INFO", "DEBUG", "TRACE"].iter().any(|t| l.contains(t)) {
            trace = false
        }
        if [
            "WARN",
            "ERROR",
            "PANIC",
            "FATAL",
            "Exception",
            "Traceback",
            "Caused by:",
        ]
        .iter()
        .any(|t| l.contains(t))
        {
            trace = true
        }
        if trace || v.rules.keep(l) {
            if pos - start > 64 {
                v.fold(start, pos, &summary(&v.src[start..pos], &re), false)?
            }
            start = pos + l.len()
        }
        pos += l.len()
    }
    if pos - start > 64 {
        v.fold(start, pos, &summary(&v.src[start..pos], &re), false)?
    }
    Ok(())
}
