//! Minimal JSON reader for {"items":[...]} (std only, no crates).
use crate::nucleo::Item;

fn field_str(seg: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let start = seg.find(&pat)? + pat.len();
    let rest = &seg[start..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => return None,
            },
            _ => out.push(c),
        }
    }
    None
}

fn field_int(seg: &str, key: &str) -> Option<i64> {
    let pat = format!("\"{}\"", key);
    let start = seg.find(&pat)? + pat.len();
    let rest = &seg[start..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start();
    let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '-').collect();
    num.parse().ok()
}

pub fn parse_items(raw: &str) -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    let mut rest = raw;
    while let Some(pos) = rest.find("\"name\"") {
        let seg = &rest[pos..];
        let next = seg[6..].find("\"name\"").map(|p| p + 6).unwrap_or(seg.len());
        let chunk = &seg[..next];
        items.push(Item {
            name: field_str(chunk, "name").ok_or("missing name")?,
            kind: field_str(chunk, "kind").ok_or("missing kind")?,
            level: field_int(chunk, "level").ok_or("missing level")?,
            status: field_str(chunk, "status").ok_or("missing status")?,
            evidence: field_int(chunk, "evidence").unwrap_or(0),
        });
        rest = &seg[next.min(seg.len())..];
        if next >= seg.len() { break; }
    }
    if items.is_empty() {
        return Err("no items".to_string());
    }
    Ok(items)
}
