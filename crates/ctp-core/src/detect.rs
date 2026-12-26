pub fn classify(text: &str) -> &'static str {
    let s = text.trim_start();
    let sample = &s[..s.floor_char_boundary(s.len().min(4096))];
    let lower = sample.to_ascii_lowercase();
    if s.starts_with(['[', '{']) && (s.trim_end().ends_with(['}', ']'])) {
        return "json";
    }
    if s.starts_with('<') || lower.contains("<html") {
        return "html";
    }
    if ["ERROR", "WARN", "INFO", "DEBUG", "PANIC", "TRACE", "FATAL"]
        .iter()
        .any(|m| sample.contains(m))
        && !sample.contains("fn ")
    {
        return "logs";
    }
    if ["select ", "create ", "insert ", "update ", "with "]
        .iter()
        .any(|p| lower.starts_with(p))
    {
        return "sql";
    }
    for (pattern, kind) in [
        ("fn ", "rust"),
        ("def ", "python"),
        ("func ", "go"),
        ("interface ", "typescript"),
        ("function ", "typescript"),
        ("=>", "typescript"),
        ("#include", "c"),
        ("public class ", "java"),
        ("const ", "javascript"),
        ("impl ", "rust"),
    ] {
        if sample.contains(pattern) {
            return kind;
        }
    }
    if let Some(first) = sample.lines().next() {
        for c in [',', '\t', '|'] {
            let n = first.matches(c).count();
            if n > 0
                && sample
                    .lines()
                    .nth(1)
                    .is_some_and(|l| l.matches(c).count() == n)
            {
                return "table";
            }
        }
    }
    if s.starts_with("# ") {
        "markdown"
    } else if sample.contains('{') && sample.contains('}') {
        "code"
    } else {
        "text"
    }
}
