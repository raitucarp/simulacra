//! Tolerant parsing of the LLM's character-sheet reply.

use super::{describable_hours, describable_sets, describable_toggles, describable_traits, DraftPatch, PatchWarning, DESCRIBABLE_COUNTS, DESCRIBABLE_TEXT, DESCRIBE_GROUP};
use crate::state::forge::edit::DraftEdit;
use crate::state::forge::fields::{CountField, HourField, ScoreField, TextField, ToggleField, TraitField, TraitSet, MAX_AGE, MAX_HOUR, MAX_SCORE};
use crate::state::forge::step::FORGE_I18N_ROOT;
use super::values::{clamped, flag, object_span, wrong_type};
use serde_json::{Map, Value};
use thiserror::Error;

/// Why a reply could not be read at all (individual bad keys are warnings instead).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ParseError {
    #[error("the reply contains no JSON object")]
    NoJsonObject,
    #[error("the reply's JSON is malformed: {0}")]
    Malformed(String),
}

impl ParseError {
    pub const fn key(&self) -> &'static str {
        match self {
            Self::NoJsonObject => "error_no_json",
            Self::Malformed(_) => "error_malformed",
        }
    }

    /// i18n key of the message (`%{detail}` carries the parser error).
    pub fn message_key(&self) -> String {
        format!("{FORGE_I18N_ROOT}.{DESCRIBE_GROUP}.{}", self.key())
    }
}

/// The JSON object of a reply (code fences and chatter around it are skipped).
pub fn json_object(raw: &str) -> Result<Map<String, Value>, ParseError> {
    let span = object_span(raw).ok_or(ParseError::NoJsonObject)?;
    serde_json::from_str(span).map_err(|e| ParseError::Malformed(e.to_string()))
}

/// Parses an LLM reply into edits; unknown keys and invalid values become warnings.
pub fn parse_described(raw: &str) -> Result<DraftPatch, ParseError> {
    json_object(raw).map(|map| parse_object(&map))
}

/// The edits of an already-read JSON object.
pub fn parse_object(map: &Map<String, Value>) -> DraftPatch {
    let mut patch = DraftPatch::default();
    for (key, value) in map.iter().filter(|(_, value)| !value.is_null()) {
        parse_entry(key, value, &mut patch);
    }
    patch
}

/// Which kind of field a sheet key names.
enum Slot {
    Text(TextField),
    Count(CountField),
    Score(ScoreField),
    Hour(HourField),
    Toggle(ToggleField),
    Trait(TraitField),
    Set(TraitSet),
}

fn slot(key: &str) -> Option<Slot> {
    let by_path = |path: &str| path == key;
    DESCRIBABLE_TEXT.iter().find(|f| by_path(f.path())).map(|f| Slot::Text(*f))
        .or_else(|| DESCRIBABLE_COUNTS.iter().find(|f| by_path(f.path())).map(|f| Slot::Count(*f)))
        .or_else(|| ScoreField::ALL.iter().find(|f| by_path(f.path())).map(|f| Slot::Score(*f)))
        .or_else(|| describable_hours().iter().find(|f| by_path(f.path())).map(|f| Slot::Hour(*f)))
        .or_else(|| describable_toggles().iter().find(|f| by_path(f.path())).map(|f| Slot::Toggle(*f)))
        .or_else(|| describable_traits().into_iter().find(|f| by_path(f.path())).map(Slot::Trait))
        .or_else(|| describable_sets().iter().find(|f| by_path(f.path())).map(|f| Slot::Set(*f)))
}

fn parse_entry(key: &str, value: &Value, patch: &mut DraftPatch) {
    let Some(slot) = slot(key) else { return patch.warnings.push(PatchWarning::UnknownField(key.to_string())) };
    let edit = match slot {
        Slot::Text(field) => match value.as_str().map(str::trim) {
            Some("") => return,
            text => text.map(|text| DraftEdit::Text(field, text.to_string())),
        },
        Slot::Count(field) => clamped(key, value, u64::from(MAX_AGE), patch).map(|n| DraftEdit::Count(field, n as u16)),
        Slot::Score(field) => clamped(key, value, u64::from(MAX_SCORE), patch).map(|n| DraftEdit::Score(field, n as u8)),
        Slot::Hour(field) => clamped(key, value, u64::from(MAX_HOUR), patch).map(|n| DraftEdit::Hour(field, n as u8)),
        Slot::Toggle(field) => flag(value).map(|on| DraftEdit::Toggle(field, on)),
        Slot::Trait(field) => {
            let Some(text) = value.as_str() else { return wrong_type(key, patch) };
            let Some(parsed) = field.parse(text) else {
                return patch.warnings.push(PatchWarning::InvalidOption { field, value: text.to_string() });
            };
            Some(DraftEdit::Trait(parsed))
        }
        Slot::Set(field) => return parse_set(field, value, patch),
    };
    match edit {
        Some(edit) => patch.edits.push(edit),
        None => wrong_type(key, patch),
    }
}

/// A multi-select from a JSON array of strings (or a single string); unknown entries warn.
fn parse_set(field: TraitSet, value: &Value, patch: &mut DraftPatch) {
    let texts: Option<Vec<&str>> = match value {
        Value::Array(items) => items.iter().map(Value::as_str).collect(),
        Value::String(text) => Some(vec![text.as_str()]),
        _ => None,
    };
    let Some(texts) = texts else { return wrong_type(field.path(), patch) };
    let (parsed, unknown) = field.parse(&texts);
    for text in unknown {
        patch.warnings.push(PatchWarning::InvalidSetOption { field, value: text.to_string() });
    }
    patch.edits.push(DraftEdit::TraitSet(parsed));
}

