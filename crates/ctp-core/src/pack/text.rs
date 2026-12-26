use super::*;
use std::collections::BTreeSet;
pub(super) fn edges(s: &str) -> String {
    if s.len() <= 200 {
        return s.into();
    }
    format!(
        "{} … {}\n",
        &s[..s.floor_char_boundary(100)],
        &s[s.ceil_char_boundary(s.len() - 60)..]
    )
}
pub(super) fn fold<S: Store>(v: &mut View<S>) -> Result<()> {
    let mut seen = BTreeSet::new();
    let mut pos = 0;
    for p in v.src.split_inclusive("\n\n") {
        let end = pos + p.len();
        let clean = p.split_whitespace().collect::<Vec<_>>().join(" ");
        if !seen.insert(clean.clone()) {
            v.fold(pos, end, "", false)?
        } else if p.len() > 4096
            || p.len() > 200 && p.bytes().all(|x| Some(&x) == p.as_bytes().first())
        {
            v.fold(pos, end, &edges(&clean), false)?
        } else if clean.len() + 64 < p.len() {
            v.fold(pos, end, &clean, false)?
        }
        pos = end
    }
    Ok(())
}
