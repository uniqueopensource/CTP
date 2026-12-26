use super::*;
pub(super) fn fold<S: Store>(v: &mut View<S>) -> Result<()> {
    let mut clean = v.src.to_owned();
    for p in [
        r"(?is)<!--.*?-->|<script\b[^>]*>.*?</script\s*>|<style\b[^>]*>.*?</style\s*>|<svg\b[^>]*>.*?</svg\s*>|<head\b[^>]*>.*?</head\s*>",
        r"(?is)</?(?:div|span|nav|footer|header|aside|meta|link|noscript|br|img|input)\b[^>]*>",
    ] {
        let re = Regex::new(p).map_err(|_| crate::Error::Policy)?;
        clean = re.replace_all(&clean, " ").into_owned()
    }
    let attrs = Regex::new(r"(?is)<([a-z0-9]+)\s[^>]*>").map_err(|_| crate::Error::Policy)?;
    let semantic = attrs
        .replace_all(&clean, "<$1>")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let outline = if semantic.len() > 8192 {
        super::text::edges(&semantic)
    } else {
        semantic
    };
    v.fold(0, v.src.len(), &outline, false)
}
