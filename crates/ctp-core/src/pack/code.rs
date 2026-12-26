use super::*;
#[cfg(not(target_arch = "wasm32"))]
fn parse(src: &str, kind: &str, opt: &Pack) -> Vec<(usize, usize)> {
    use tree_sitter::{Language, Parser};
    let lang: Language = match kind {
        "rust" => tree_sitter_rust::LANGUAGE.into(),
        "python" => tree_sitter_python::LANGUAGE.into(),
        "javascript" => tree_sitter_javascript::LANGUAGE.into(),
        "typescript" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "java" => tree_sitter_java::LANGUAGE.into(),
        "c" => tree_sitter_c::LANGUAGE.into(),
        "go" => tree_sitter_go::LANGUAGE.into(),
        "sql" => tree_sitter_sequel::LANGUAGE.into(),
        _ => return vec![],
    };
    let mut parser = Parser::new();
    if parser.set_language(&lang).is_err() {
        return vec![];
    }
    let Some(tree) = parser.parse(src, None) else {
        return vec![];
    };
    let mut stack = vec![tree.root_node()];
    let mut ranges = vec![];
    while let Some(node) = stack.pop() {
        if matches!(
            node.kind(),
            "function_item"
                | "function_definition"
                | "function_declaration"
                | "method_definition"
                | "method_declaration"
                | "arrow_function"
                | "constructor_declaration"
        ) && let Some(body) = node.child_by_field_name("body")
        {
            if opt.focus.iter().any(|x| src[node.byte_range()].contains(x)) {
                continue;
            }
            let mut a = body.start_byte();
            let mut b = body.end_byte();
            if kind == "python"
                && let Some(first) = body.named_child(0)
                && src[first.byte_range()].starts_with(['\'', '"'])
            {
                a = first.end_byte()
            }
            if src[a..b].starts_with('{') && src[a..b].ends_with('}') {
                a += 1;
                b -= 1
            }
            ranges.push((a, b));
            continue;
        }
        if kind == "sql"
            && matches!(node.kind(), "values" | "list" | "subquery")
            && node.byte_range().len() > 200
        {
            ranges.push((node.start_byte(), node.end_byte()));
            continue;
        }
        let mut cursor = node.walk();
        stack.extend(node.named_children(&mut cursor))
    }
    ranges.sort();
    ranges
}
pub(super) fn fold<S: Store>(v: &mut View<S>, kind: &str, opt: &Pack) -> Result<()> {
    if kind == "sql" && opt.focus.iter().any(|f| v.src.contains(f)) {
        return Ok(());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let ranges = parse(v.src, kind, opt);
        if !ranges.is_empty() {
            for (a, b) in ranges {
                v.fold(a, b, "", true)?
            }
            return Ok(());
        }
    }
    if opt.focus.iter().any(|f| v.src.contains(f)) {
        return Ok(());
    }
    if kind == "sql" {
        return v.fold(0, v.src.len(), &super::text::edges(v.src), true);
    }
    let mut pos = 0;
    let mut start = 0;
    for line in v.src.split_inclusive('\n') {
        if !line.starts_with(char::is_whitespace)
            || [
                "//",
                "/*",
                "*",
                "#",
                "import ",
                "const ",
                "type ",
                "def ",
                "fn ",
                "pub ",
                "function ",
            ]
            .iter()
            .any(|p| line.trim_start().starts_with(*p))
        {
            v.fold(start, pos, "", true)?;
            start = pos + line.len()
        }
        pos += line.len()
    }
    v.fold(start, pos, "", true)
}
