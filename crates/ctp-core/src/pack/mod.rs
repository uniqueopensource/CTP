mod code;
mod html;
mod json;
mod logs;
mod table;
mod text;
use crate::{
    Result,
    policy::Pack,
    store::{Pointer, Store},
};
use regex::Regex;
#[derive(Default)]
pub struct Rules {
    pub patterns: Vec<Regex>,
}
impl Rules {
    fn keep(&self, s: &str) -> bool {
        self.patterns.iter().any(|p| p.is_match(s))
    }
}
struct View<'a, S> {
    src: &'a str,
    out: String,
    last: usize,
    index: Vec<Pointer>,
    store: &'a mut S,
    rules: &'a Rules,
}
impl<S: Store> View<'_, S> {
    fn fold(&mut self, a: usize, b: usize, preview: &str, code: bool) -> Result<()> {
        let Some(part) = self.src.get(a..b) else {
            return Ok(());
        };
        if a < self.last || part.len() < preview.len() + 30 || self.rules.keep(part) {
            return Ok(());
        }
        let digest = self.store.put(part)?;
        let id = digest[..8].to_string();
        let n = part.lines().count();
        let mut marker = if code {
            format!("/* @ref:{id} ({n} lines) */")
        } else {
            format!("[... {n} lines omitted | expand: @ref:{id} ...]")
        };
        if part.ends_with('\n') {
            marker.push('\n')
        }
        if marker.len() + preview.len() >= part.len() {
            return Ok(());
        }
        self.out.push_str(&self.src[self.last..a]);
        let start = self.out.len();
        self.out.push_str(preview);
        self.out.push_str(&marker);
        self.index.push(Pointer {
            id,
            digest,
            start,
            end: self.out.len(),
        });
        self.last = b;
        Ok(())
    }
}
pub fn pack(
    src: &str,
    kind: &str,
    opt: &Pack,
    rules: &Rules,
    store: &mut impl Store,
) -> Result<(String, Vec<Pointer>)> {
    if src.len() < opt.min_bytes {
        return Ok((src.into(), vec![]));
    }
    let mut v = View {
        src,
        out: String::new(),
        last: 0,
        index: vec![],
        store,
        rules,
    };
    match kind {
        "json" => v.fold(0, src.len(), &json::summarize(src), false)?,
        "logs" => logs::fold(&mut v)?,
        "html" => html::fold(&mut v)?,
        "table" | "csv" | "tsv" => v.fold(0, src.len(), &table::summarize(src), false)?,
        "text" | "markdown" => text::fold(&mut v)?,
        _ => code::fold(&mut v, kind, opt)?,
    }
    v.out.push_str(&src[v.last..]);
    Ok((v.out, v.index))
}
