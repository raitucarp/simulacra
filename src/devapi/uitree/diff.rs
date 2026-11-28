//! Expected versus actual: two dumps compared element by element (by stable path) and field by
//! field, with ignored fields and a bounds tolerance.

use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

/// The differences between the `expected` and `actual` dumps.
pub fn diff(expected: &Value, actual: &Value, ignore: &[String], tolerance: f64) -> Value {
    let (expected, actual) = (by_path(expected), by_path(actual));
    let mut differences = Vec::new();
    for (path, want) in &expected {
        match actual.get(path) {
            None => differences.push(json!({ "path": path, "kind": "missing", "expected": want })),
            Some(have) => differences.extend(changed(path, want, have, ignore, tolerance)),
        }
    }
    for (path, have) in &actual {
        if !expected.contains_key(path) {
            differences.push(json!({ "path": path, "kind": "unexpected", "actual": have }));
        }
    }
    let count = |kind: &str| differences.iter().filter(|d| d["kind"] == kind).count();
    let summary = json!({ "missing": count("missing"), "unexpected": count("unexpected"), "changed": count("changed") });
    json!({ "equal": differences.is_empty(), "differences": differences, "summary": summary })
}

/// The elements of a dump by path.
fn by_path(dump: &Value) -> BTreeMap<String, Map<String, Value>> {
    let elements = dump.get("elements").and_then(Value::as_array).cloned().unwrap_or_default();
    elements
        .into_iter()
        .filter_map(|element| match element {
            Value::Object(map) => map.get("path").and_then(Value::as_str).map(str::to_string).map(|path| (path, map)),
            _ => None,
        })
        .collect()
}

/// The changed fields of one element.
fn changed(path: &str, want: &Map<String, Value>, have: &Map<String, Value>, ignore: &[String], tolerance: f64) -> Vec<Value> {
    let keys: BTreeSet<&String> = want.keys().chain(have.keys()).filter(|key| key.as_str() != "path" && !ignore.contains(key)).collect();
    keys.into_iter()
        .filter(|key| !same(key, want.get(*key), have.get(*key), tolerance))
        .map(|key| json!({ "path": path, "kind": "changed", "field": key, "expected": want.get(key), "actual": have.get(key) }))
        .collect()
}

fn same(key: &str, want: Option<&Value>, have: Option<&Value>, tolerance: f64) -> bool {
    match (want, have) {
        (Some(Value::Array(a)), Some(Value::Array(b))) if key == "bounds" && a.len() == b.len() => {
            a.iter().zip(b).all(|(x, y)| (x.as_f64().unwrap_or(f64::NAN) - y.as_f64().unwrap_or(f64::NAN)).abs() <= tolerance)
        }
        (a, b) => a == b,
    }
}
