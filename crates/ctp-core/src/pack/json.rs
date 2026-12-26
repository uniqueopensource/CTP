use serde_json::{Value, json};
use std::collections::BTreeMap;
fn visit(v: &Value, seen: &mut BTreeMap<String, usize>) -> Value {
    match v {
        Value::Object(m) => Value::Object(
            m.iter()
                .filter(|(_, v)| {
                    !v.is_null()
                        && v.as_str() != Some("")
                        && v.as_array().is_none_or(|a| !a.is_empty())
                })
                .map(|(k, v)| (k.clone(), visit(v, seen)))
                .collect(),
        ),
        Value::Array(a) => {
            let n = a.len();
            let rows: Vec<_> = a
                .iter()
                .enumerate()
                .filter(|(i, _)| n <= 16 || *i < 4 || *i + 2 >= n)
                .map(|(_, x)| visit(x, seen))
                .collect();
            if let Some(Value::Object(m)) = rows.first()
                && rows.len() > 1
                && rows
                    .iter()
                    .all(|v| v.as_object().is_some_and(|o| m.keys().eq(o.keys())))
            {
                let cols: Vec<_> = m.keys().collect();
                let data: Vec<Vec<_>> = rows
                    .iter()
                    .map(|v| cols.iter().map(|&k| &v[k]).collect())
                    .collect();
                json!({"columns":cols,"rows":data,"total":n})
            } else if n > 16 {
                json!({"sample":rows,"total":n})
            } else {
                Value::Array(rows)
            }
        }
        Value::String(s) if s.len() > 48 => {
            let next = seen.len() + 1;
            if let Some(n) = seen.get(s) {
                json!(format!("same string #{n}"))
            } else {
                seen.insert(s.clone(), next);
                json!(format!("#{next} {}…", &s[..s.floor_char_boundary(48)]))
            }
        }
        _ => v.clone(),
    }
}
pub fn summarize(s: &str) -> String {
    match serde_json::from_str(s) {
        Ok(v) => format!("{}\n", visit(&v, &mut BTreeMap::new())),
        Err(_) => super::text::edges(s),
    }
}
