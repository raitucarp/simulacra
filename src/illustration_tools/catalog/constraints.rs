//! The rules a prompt states for a key: its own hand-written ones, then the family's
//! (palace landmarks, layer alignment and key colours, whole-canvas scenes) and no text.

use super::defaults::{layer_constraint, CANVAS_FILL, LAYER_KEEP, NO_TEXT};
use super::subjects::Subjects;
use crate::illustration_tools::keys::{tint_role, EntryInfo};
use crate::illustration_tools::palace::{landmarks, PALACE_CANVAS};
use crate::illustration_tools::pystr::{capitalize_first, strip};

/// Every constraint of `key`, in prompt order.
pub fn constraints_of(key: &str, info: &EntryInfo, subjects: &Subjects) -> Vec<String> {
    let own: Vec<String> = subjects.items.get(key).map(|item| item.constraints.iter().map(|c| strip(c).to_string()).filter(|c| !c.is_empty()).collect()).unwrap_or_default();
    let mut out = own.clone();
    if info.group == "palace" && !own.iter().any(|c| c.to_lowercase().contains("landmark")) {
        out.push(palace_constraint(key.rsplit('/').next().unwrap_or(key)));
    }
    if info.layered {
        out.push(LAYER_KEEP.to_string());
        if let Some(rule) = layer_constraint(tint_role(key)) {
            out.push(rule.to_string());
        }
    }
    if info.fit == "canvas" && !info.layered {
        out.push(CANVAS_FILL.to_string());
    }
    out.push(NO_TEXT.to_string());
    out
}

/// Where a room's five landmarks must stay, as fractions of the canvas.
pub fn palace_constraint(room: &str) -> String {
    let (width, height) = PALACE_CANVAS;
    let marks: Vec<String> = landmarks(room).iter().map(|(name, x, y)| format!("{name} at ({:.2}, {:.2})", f64::from(*x) / width, f64::from(*y) / height)).collect();
    format!("keep the five landmarks exactly where the reference has them, as fractions of width and height from the top left: {}", marks.join(", "))
}

/// Constraints as sentences: capitalised, each ending in a full stop.
pub fn join_constraints<'a>(constraints: impl IntoIterator<Item = &'a String>) -> String {
    let sentences: Vec<String> = constraints
        .into_iter()
        .map(|text| strip(text))
        .filter(|text| !text.is_empty())
        .map(|text| {
            let text = capitalize_first(text);
            if text.ends_with(['.', '!', '?']) {
                text
            } else {
                text + "."
            }
        })
        .collect();
    sentences.join(" ")
}
