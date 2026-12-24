//! Minimal gettext reader for the bundled .po files (no plurals or contexts).
use std::collections::HashMap;

pub const ES: &str = include_str!("../../../po/es.po");

fn unquote(s: &str) -> String {
    let s = s.trim();
    let s = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or("");
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some(o) => out.push(o),
            None => {}
        }
    }
    out
}

pub fn parse_po(po: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let (mut id, mut st, mut in_str, mut fuzzy) = (String::new(), String::new(), false, false);
    for line in po.lines().chain([""]) {
        if let Some(rest) = line.strip_prefix("msgid ") {
            id = unquote(rest);
            in_str = false;
        } else if let Some(rest) = line.strip_prefix("msgstr ") {
            st = unquote(rest);
            in_str = true;
        } else if line.starts_with('"') {
            if in_str { &mut st } else { &mut id }.push_str(&unquote(line));
        } else if line.starts_with("#,") && line.contains("fuzzy") {
            fuzzy = true;
        } else if line.trim().is_empty() {
            if !id.is_empty() && !st.is_empty() && !fuzzy {
                map.insert(std::mem::take(&mut id), std::mem::take(&mut st));
            }
            (id, st, in_str, fuzzy) = Default::default();
        }
    }
    map
}
