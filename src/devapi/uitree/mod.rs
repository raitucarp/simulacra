//! The UI tree as plain data: registered elements read from the last frame ([`Node`]), queries
//! that find them, the deterministic dump for golden files and the diff of two dumps. Nothing
//! here touches gpui, so it is unit tested.

mod diff;
mod dump;
mod query;

pub use diff::diff;
pub use dump::{dump, stable_path};
pub use query::{resolve_one, search, ElementQuery};

use serde_json::{json, Value};

/// One registered element.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    /// Path segments as gpui prints them.
    pub segments: Vec<String>,
    /// Segments that identify the element across runs (no view ids or random uuids).
    pub stable: Vec<String>,
    pub role: Option<String>,
    pub label: Option<String>,
    pub value: Option<String>,
    pub description: Option<String>,
    pub placeholder: Option<String>,
    /// Text painted inside the element, in paint order.
    pub text: String,
    pub checked: Option<bool>,
    pub selected: Option<bool>,
    pub expanded: Option<bool>,
    pub disabled: bool,
    pub visible: bool,
    pub focused: bool,
    /// `(x, y, width, height)` in logical pixels.
    pub bounds: (f64, f64, f64, f64),
}

/// Joins path segments with `/` (a `/` or `%` inside a segment is percent-escaped).
pub fn join_path(segments: &[String]) -> String {
    segments.iter().map(|segment| segment.replace('%', "%25").replace('/', "%2F")).collect::<Vec<_>>().join("/")
}

/// Splits a joined path (or a selector) back into segments.
pub fn split_path(path: &str) -> Vec<String> {
    path.split('/').filter(|segment| !segment.is_empty()).map(|segment| segment.replace("%2F", "/").replace("%25", "%")).collect()
}

impl Node {
    /// The joined path.
    pub fn path(&self) -> String {
        join_path(&self.segments)
    }

    /// Whether `other` lies inside this element.
    pub fn contains(&self, other: &Node) -> bool {
        other.segments.len() > self.segments.len() && other.segments.starts_with(&self.segments)
    }

    /// The element as the API returns it.
    pub fn to_json(&self) -> Value {
        let (x, y, width, height) = self.bounds;
        json!({
            "path": self.path(),
            "id": self.segments.last(),
            "role": self.role, "label": self.label, "value": self.value,
            "description": self.description, "placeholder": self.placeholder,
            "text": (!self.text.is_empty()).then_some(&self.text),
            "checked": self.checked, "selected": self.selected, "expanded": self.expanded,
            "disabled": self.disabled, "visible": self.visible, "focused": self.focused,
            "bounds": { "x": x, "y": y, "width": width, "height": height },
            "depth": self.segments.len(),
        })
    }
}

/// Orders nodes top to bottom, then left to right, then by path (a stable order).
pub fn sort_nodes(nodes: &mut [Node]) {
    nodes.sort_by(|a, b| {
        let key = |n: &Node| (n.bounds.1, n.bounds.0);
        key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.segments.cmp(&b.segments))
    });
}

#[cfg(test)]
mod tests;
