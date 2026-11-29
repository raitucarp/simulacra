//! The golden dump of a picture: what the interface says (roles, names, texts, states and
//! places), without the layers that only lay it out, under short paths.

use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// A path keeps this many of its last segments.
const KEPT_SEGMENTS: usize = 2;
/// An element with one of these says something.
const TELLING: [&str; 6] = ["role", "label", "text", "value", "description", "placeholder"];
/// An entity number has at least this many digits.
const ENTITY_DIGITS: usize = 7;
/// The segment every open menu has in its path.
const MENU: &str = "popup-menu";

/// `dump` cut down to what a golden comparison needs; only the open menus with `menus_only`.
pub fn slim(dump: &Value, menus_only: bool) -> Value {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let elements = dump.get("elements").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_object);
    let kept: Vec<Value> = elements.filter(|element| says_something(element) && (!menus_only || in_menu(element))).map(|element| renamed(element, &mut seen)).collect();
    json!({ "elements": kept, "version": dump.get("version") })
}

fn says_something(element: &Map<String, Value>) -> bool {
    element.get("visible") == Some(&Value::Bool(true)) && TELLING.iter().any(|key| element.contains_key(*key))
}

fn path(element: &Map<String, Value>) -> &str {
    element.get("path").and_then(Value::as_str).unwrap_or_default()
}

fn in_menu(element: &Map<String, Value>) -> bool {
    path(element).split('/').any(|segment| segment.split('#').next() == Some(MENU))
}

/// `segment` without the entity number the kit ends some ids with (`input-12884906942`).
fn without_entity(segment: &str) -> &str {
    match segment.rsplit_once('-') {
        Some((name, number)) if number.len() >= ENTITY_DIGITS && number.bytes().all(|byte| byte.is_ascii_digit()) => name,
        _ => segment,
    }
}

/// `element` under a short path (numbered when several share it), without what is always so.
fn renamed(element: &Map<String, Value>, seen: &mut HashMap<String, usize>) -> Value {
    let full = path(element).split('#').next().unwrap_or_default();
    let segments: Vec<&str> = full.split('/').map(without_entity).collect();
    let short = segments[segments.len().saturating_sub(KEPT_SEGMENTS)..].join("/");
    let count = seen.entry(short.clone()).or_default();
    *count += 1;
    let short = if *count == 1 { short } else { format!("{short}#{count}") };
    let mut element = element.clone();
    element.remove("visible");
    element.insert("path".into(), Value::from(short));
    Value::Object(element)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_telling_elements_stay_under_short_unique_paths() {
        let dump = json!({ "version": 1, "elements": [
            { "path": "shell/center/card", "visible": true, "bounds": [0, 0, 1, 1] },
            { "path": "shell/center/card/reply", "visible": true, "role": "button" },
            { "path": "shell/right/card/reply", "visible": true, "role": "button" },
            { "path": "shell/center/card/hidden", "visible": false, "role": "button" },
            { "path": "root/popup-menu/items/0", "visible": true, "label": "Reply" },
            { "path": "form/input-12884906942/state-2", "visible": true, "value": "x" },
        ] });
        let all = slim(&dump, false);
        let paths: Vec<&str> = all["elements"].as_array().expect("a list").iter().filter_map(|element| element["path"].as_str()).collect();
        assert_eq!(paths, ["card/reply", "card/reply#2", "items/0", "input/state-2"]);
        assert!(all["elements"][0].get("visible").is_none() && all["version"] == 1);
        assert_eq!(slim(&dump, true)["elements"].as_array().map(Vec::len), Some(1));
    }
}
