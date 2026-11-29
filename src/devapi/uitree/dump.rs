//! The semantic dump for golden files: every element under its stable path (repeats numbered in
//! screen order), only meaningful fields, keys in alphabetical order and bounds rounded to whole
//! logical pixels, so two runs of the same UI dump identically.

use super::{join_path, Node};
use serde_json::{Map, Value};
use std::collections::HashMap;

/// Version of the dump format.
pub const DUMP_VERSION: u64 = 1;

/// The stable path of `node`.
pub fn stable_path(node: &Node) -> String {
    join_path(&node.stable)
}

/// Dumps `nodes` (in screen order, as [`super::sort_nodes`] leaves them).
pub fn dump(nodes: &[Node], with_bounds: bool) -> Value {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut elements: Vec<(String, Value)> = nodes
        .iter()
        .map(|node| {
            let base = stable_path(node);
            let count = seen.entry(base.clone()).or_default();
            *count += 1;
            let path = if *count == 1 { base } else { format!("{base}#{count}") };
            let entry = entry(&path, node, with_bounds);
            (path, entry)
        })
        .collect();
    elements.sort_by(|a, b| a.0.cmp(&b.0));
    let mut root = Map::new();
    root.insert("elements".into(), Value::from(elements.into_iter().map(|(_, entry)| entry).collect::<Vec<_>>()));
    root.insert("version".into(), Value::from(DUMP_VERSION));
    Value::Object(root)
}

/// One element's entry, keys in alphabetical order, defaults left out.
fn entry(path: &str, node: &Node, with_bounds: bool) -> Value {
    let mut fields: Vec<(&str, Value)> = Vec::new();
    if with_bounds {
        let (x, y, w, h) = node.bounds;
        fields.push(("bounds", Value::from(vec![x.round(), y.round(), w.round(), h.round()])));
    }
    let flags = [("checked", node.checked), ("expanded", node.expanded), ("selected", node.selected)];
    fields.extend(flags.into_iter().filter_map(|(key, flag)| flag.map(|flag| (key, Value::from(flag)))));
    if node.disabled {
        fields.push(("disabled", Value::Bool(true)));
    }
    let texts = [("description", &node.description), ("label", &node.label), ("placeholder", &node.placeholder), ("role", &node.role), ("value", &node.value)];
    fields.extend(texts.into_iter().filter_map(|(key, text)| text.clone().map(|text| (key, Value::from(text)))));
    fields.push(("path", Value::from(path)));
    if !node.text.is_empty() {
        fields.push(("text", Value::from(node.text.clone())));
    }
    fields.push(("visible", Value::Bool(node.visible)));
    fields.sort_by(|a, b| a.0.cmp(b.0));
    Value::Object(fields.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
}
