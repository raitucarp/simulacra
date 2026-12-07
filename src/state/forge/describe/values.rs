//! Reading single values of a character-sheet reply: numbers (clamped with a warning),
//! switches and the reply's outer JSON span.

use super::{DraftPatch, PatchWarning};
use serde_json::Value;

const OBJECT_OPEN: char = '{';
const OBJECT_CLOSE: char = '}';
const TRUE_WORDS: [&str; 3] = ["true", "yes", "on"];
const FALSE_WORDS: [&str; 3] = ["false", "no", "off"];

/// The outermost `{…}` span, which skips code fences and chatter around the object.
pub(super) fn object_span(raw: &str) -> Option<&str> {
    let start = raw.find(OBJECT_OPEN)?;
    let end = raw.rfind(OBJECT_CLOSE)?;
    (end > start).then(|| &raw[start..=end])
}

/// A whole number from a JSON number or numeric string (fractions are rounded).
pub(super) fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// A switch from a JSON boolean or a yes/no word.
pub(super) fn flag(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(on) => Some(*on),
        Value::String(s) => {
            let word = s.trim().to_ascii_lowercase();
            TRUE_WORDS.contains(&word.as_str()).then_some(true).or(FALSE_WORDS.contains(&word.as_str()).then_some(false))
        }
        _ => None,
    }
}

pub(super) fn wrong_type(key: &str, patch: &mut DraftPatch) {
    patch.warnings.push(PatchWarning::WrongType(key.to_string()));
}

/// The rounded number in `0..=max`; out-of-range values are clamped with a warning.
pub(super) fn clamped(key: &str, value: &Value, max: u64, patch: &mut DraftPatch) -> Option<u64> {
    let raw = number(value).filter(|n| n.is_finite())?.round();
    let bounded = raw.clamp(0.0, max as f64);
    if bounded != raw {
        let out_of_range = PatchWarning::OutOfRange { field: key.to_string(), value: raw.to_string() };
        patch.warnings.push(out_of_range);
    }
    Some(bounded as u64)
}
