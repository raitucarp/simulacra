//! The English locale as dotted key → text, read with the same simple rules as the original
//! tooling (two-space indentation, `name: value` lines, double-quoted values unquoted).

use crate::illustration_tools::pystr::{lstrip, splitlines, strip};
use std::collections::HashMap;
use std::path::Path;

/// Dotted key → text of the locale file at `path` (empty when there is none).
pub fn flatten_locale(path: &Path) -> HashMap<String, String> {
    std::fs::read_to_string(path).map(|text| flatten(&text)).unwrap_or_default()
}

/// Dotted key → text of locale `text`.
pub fn flatten(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut stack: Vec<String> = Vec::new();
    for line in splitlines(text) {
        let stripped = lstrip(line);
        if stripped.is_empty() || stripped.starts_with('#') || !stripped.contains(':') {
            continue;
        }
        let depth = (line.chars().count() - stripped.chars().count()) / 2;
        let (name, value) = stripped.split_once(':').unwrap_or((stripped, ""));
        stack.truncate(depth);
        stack.push(strip(name).to_string());
        let value = strip(value);
        if !value.is_empty() {
            out.insert(stack.join("."), unquote(value));
        }
    }
    out
}

/// `"text"` without its quotes and with `\"` unescaped; anything else as it is.
fn unquote(value: &str) -> String {
    let quoted = value.chars().count() >= 2 && value.starts_with('"') && value.ends_with('"');
    if quoted {
        value[1..value.len() - 1].replace("\\\"", "\"")
    } else {
        value.to_string()
    }
}
