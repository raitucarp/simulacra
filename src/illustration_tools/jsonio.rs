//! JSON files of the tooling: read leniently (a missing file is `None`), written with sorted
//! keys, two-space indentation and a final newline, through a `.partial` file that replaces the
//! target only once it is complete.

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};
use std::path::Path;

/// The parsed JSON of `path`, or `None` when there is no such file.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, String> {
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map(Some).map_err(|e| format!("{}: {e}", path.display()))
}

/// `value` with the keys of every object in sorted order.
pub fn sorted(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map.into_iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(entries.into_iter().map(|(key, value)| (key, sorted(value))).collect::<Map<String, Value>>())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sorted).collect()),
        other => other,
    }
}

/// `data` as pretty JSON with sorted keys and a final newline.
pub fn to_sorted_text(data: &impl Serialize) -> Result<String, String> {
    let value = serde_json::to_value(data).map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&sorted(value)).map(|text| text + "\n").map_err(|e| e.to_string())
}

/// Writes `text` to `path` through `<path>.partial`, creating the folder first.
pub fn write_text(path: &Path, text: &str) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("{}: {e}", path.display());
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(fail)?;
    }
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    std::fs::write(&partial, text).map_err(fail)?;
    std::fs::rename(&partial, path).map_err(fail)
}

/// Writes `data` as sorted pretty JSON (see [`to_sorted_text`]).
pub fn write_json(path: &Path, data: &impl Serialize) -> Result<(), String> {
    write_text(path, &to_sorted_text(data)?)
}
