//! "Describe in words": an LLM prompt for a strict-JSON character sheet, and a tolerant parser
//! that turns the reply into a [`DraftPatch`]. No network here: the UI sends the prompt through
//! the configured LLM client and passes the reply text back in.
//!
//! The sheet covers every field of the forge, the Grimoire included, except the handle and the
//! avatar initial (both follow the name) and the engine (the user's own model settings).

mod parse;
mod prompt;
mod values;

pub use parse::{json_object, parse_described, parse_object, ParseError};
pub use prompt::{describe_prompt, describe_prompt_with};

use super::draft::AgentDraft;
use super::edit::DraftEdit;
use super::fields::{CountField, HourField, ScoreField, TextField, ToggleField, TraitField, TraitSet};
use super::step::FORGE_I18N_ROOT;

pub(crate) const DESCRIBE_GROUP: &str = "describe";

/// Free-text fields the LLM may fill: all of them but the handle and the avatar initial.
pub const DESCRIBABLE_TEXT: [TextField; 20] = [
    TextField::Name,
    TextField::Description,
    TextField::Occupation,
    TextField::Bio,
    TextField::Pronouns,
    TextField::LocationCulture,
    TextField::Hobbies,
    TextField::CoreValues,
    TextField::DailyRoutine,
    TextField::CurrentMood,
    TextField::PrimaryLanguage,
    TextField::SecondaryLanguages,
    TextField::SignaturePhrases,
    TextField::TypingQuirks,
    TextField::AvoidedWords,
    TextField::PreferredTopics,
    TextField::Tritype,
    TextField::CustomMentionInstruction,
    TextField::SystemPrompt,
    TextField::PromptTemplate,
];

/// Whole-number fields the LLM may fill.
pub const DESCRIBABLE_COUNTS: [CountField; 1] = [CountField::Age];

/// Score fields the LLM may fill (all of them).
pub fn describable_scores() -> &'static [ScoreField] {
    ScoreField::ALL
}

/// Hour fields the LLM may fill (all of them).
pub fn describable_hours() -> &'static [HourField] {
    HourField::ALL
}

/// On/off switches the LLM may fill (all of them, the Grimoire's included).
pub fn describable_toggles() -> &'static [ToggleField] {
    ToggleField::ALL
}

/// Choice fields the LLM may fill (all of them, the Grimoire's included).
pub fn describable_traits() -> Vec<TraitField> {
    TraitField::ALL.to_vec()
}

/// Multi-select fields the LLM may fill (all of them), as JSON arrays.
pub fn describable_sets() -> &'static [TraitSet] {
    TraitSet::ALL
}

/// Something in the LLM reply that was skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchWarning {
    /// A key that is not a describable field.
    UnknownField(String),
    /// A choice value that is not one of the field's options.
    InvalidOption { field: TraitField, value: String },
    /// An array entry that is not one of a multi-select's options (the rest are kept).
    InvalidSetOption { field: TraitSet, value: String },
    /// A value of the wrong JSON type for its field.
    WrongType(String),
    /// A number outside its field's range (it was clamped).
    OutOfRange { field: String, value: String },
}

impl PatchWarning {
    pub const fn key(&self) -> &'static str {
        match self {
            Self::UnknownField(_) => "warn_unknown_field",
            Self::InvalidOption { .. } | Self::InvalidSetOption { .. } => "warn_invalid_option",
            Self::WrongType(_) => "warn_wrong_type",
            Self::OutOfRange { .. } => "warn_out_of_range",
        }
    }

    /// i18n key of the message (interpolates `%{field}` and `%{value}`).
    pub fn message_key(&self) -> String {
        format!("{FORGE_I18N_ROOT}.{DESCRIBE_GROUP}.{}", self.key())
    }

    /// The offending field name.
    pub fn field(&self) -> &str {
        match self {
            Self::UnknownField(field) | Self::WrongType(field) | Self::OutOfRange { field, .. } => field,
            Self::InvalidOption { field, .. } => field.path(),
            Self::InvalidSetOption { field, .. } => field.path(),
        }
    }
}

/// Edits parsed from an LLM reply, plus whatever had to be skipped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DraftPatch {
    pub edits: Vec<DraftEdit>,
    pub warnings: Vec<PatchWarning>,
}

impl DraftPatch {
    /// Keeps only the edits of fields in `paths` (and the warnings about them).
    #[must_use]
    pub fn only(self, paths: &[&str]) -> Self {
        let edits = self.edits.into_iter().filter(|edit| paths.contains(&edit.path())).collect();
        let warnings = self.warnings.into_iter().filter(|warning| paths.contains(&warning.field())).collect();
        Self { edits, warnings }
    }
}

impl AgentDraft {
    /// Applies every edit of `patch` as a single undo step.
    pub fn apply_patch(&mut self, patch: &DraftPatch) -> bool {
        self.edit_all(&patch.edits)
    }
}
