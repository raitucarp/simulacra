//! How a kind is written: the `posts.kind_json` payload of a feeling, and the serde form of
//! [`PostKind`] inside a post's JSON (a plain key, as before kinds carried data, or
//! `{"feeling": {…}}`). Field names are persisted: never rename one.

use super::{Intensity, PostKind};
use crate::domain::canvas::CanvasSpec;
use crate::domain::publish::PublicationSpec;
use crate::domain::frames::FrameSpec;
use crate::domain::rules::RuleSpec;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A feeling's stored fields.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct FeelingPayload {
    emojis: Vec<String>,
    intensity: Intensity,
    #[serde(skip_serializing_if = "String::is_empty")]
    note: String,
}

/// A kind as written in a post's JSON.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Wire {
    Key(String),
    Feeling { feeling: FeelingPayload },
    Rule { rule: Box<RuleSpec> },
    Canvas { canvas: Box<CanvasSpec> },
    Alchemy { alchemy: Box<crate::domain::alchemy::AlchemySpec> },
    Publication { publication: Box<PublicationSpec> },
    Frame { frame: Box<FrameSpec> },
}

/// The feeling stored as `json` (no emojis when it cannot be read).
pub(super) fn feeling_from_json(json: &str) -> PostKind {
    let FeelingPayload { emojis, intensity, note } = serde_json::from_str(json).unwrap_or_default();
    PostKind::Feeling { emojis, intensity, note }
}

/// The rule stored as `json`; a rule that cannot be read is kept as an empty, switched-off
/// rule so its post is never lost.
pub(super) fn rule_from_json(json: &str) -> PostKind {
    PostKind::Rule(Box::new(serde_json::from_str(json).unwrap_or_else(|_| unreadable_rule())))
}

/// The board stored as `json`, tidied; one that cannot be read opens empty.
pub(super) fn canvas_from_json(json: &str) -> PostKind {
    let spec: CanvasSpec = serde_json::from_str(json).unwrap_or_default();
    PostKind::Canvas(Box::new(spec.tidied()))
}

/// The publication stored as `json` (an empty one when it cannot be read).
pub(super) fn publication_from_json(json: &str) -> PostKind {
    PostKind::Publication(Box::new(serde_json::from_str(json).unwrap_or_default()))
}

fn unreadable_rule() -> RuleSpec {
    use crate::domain::rules::{RuleLimits, RuleScope, Trigger};
    RuleSpec { scope: RuleScope::Matching, when: Trigger::Edited, conditions: Vec::new(), then: Vec::new(), enabled: false, limits: RuleLimits::default(), recipe: None }
}

pub(super) fn payload_json(kind: &PostKind) -> String {
    match kind {
        PostKind::Rule(spec) => serde_json::to_string(spec).unwrap_or_default(),
        PostKind::Canvas(spec) => serde_json::to_string(spec).unwrap_or_default(),
        PostKind::Alchemy(spec) => serde_json::to_string(spec).unwrap_or_default(),
        PostKind::Publication(spec) => serde_json::to_string(spec).unwrap_or_default(),
        PostKind::Frame(spec) => serde_json::to_string(spec).unwrap_or_default(),
        PostKind::Feeling { emojis, intensity, note } => serde_json::to_string(&FeelingPayload { emojis: emojis.clone(), intensity: *intensity, note: note.clone() }).unwrap_or_default(),
        _ => String::new(),
    }
}

impl Serialize for PostKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Feeling { emojis, intensity, note } => Wire::Feeling { feeling: FeelingPayload { emojis: emojis.clone(), intensity: *intensity, note: note.clone() } }.serialize(serializer),
            Self::Rule(spec) => Wire::Rule { rule: spec.clone() }.serialize(serializer),
            Self::Canvas(spec) => Wire::Canvas { canvas: spec.clone() }.serialize(serializer),
            Self::Alchemy(spec) => Wire::Alchemy { alchemy: spec.clone() }.serialize(serializer),
            Self::Publication(spec) => Wire::Publication { publication: spec.clone() }.serialize(serializer),
            Self::Frame(spec) => Wire::Frame { frame: spec.clone() }.serialize(serializer),
            other => Wire::Key(other.key().to_string()).serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for PostKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Wire::deserialize(deserializer)? {
            Wire::Key(key) => PostKind::from_stored(&key, ""),
            Wire::Feeling { feeling } => PostKind::Feeling { emojis: feeling.emojis, intensity: feeling.intensity, note: feeling.note },
            Wire::Rule { rule } => PostKind::Rule(rule),
            Wire::Canvas { canvas } => PostKind::Canvas(canvas),
            Wire::Alchemy { alchemy } => PostKind::Alchemy(alchemy),
            Wire::Publication { publication } => PostKind::Publication(publication),
            Wire::Frame { frame } => PostKind::Frame(frame),
        })
    }
}
