//! Text World Theory (Werth, Gavins): the world-builders a text sets up (time, place,
//! enactors, objects) and the function-advancing propositions that move it on. Both are
//! extracted, then the user's edits (stored on the post) are laid over them.

use super::world_extract::{builders, propositions};
use serde::{Deserialize, Serialize};

/// What a world-builder builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum WorldKind {
    #[default]
    Time,
    Place,
    Enactor,
    Object,
}

impl WorldKind {
    pub const ALL: [Self; 4] = [Self::Time, Self::Place, Self::Enactor, Self::Object];

    /// Stable key (stored edits, locale keys `studio.world.<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Time => "time",
            Self::Place => "place",
            Self::Enactor => "enactor",
            Self::Object => "object",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }
}

/// One world-builder.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorldEntry {
    /// A [`WorldKind`] key.
    pub kind: String,
    pub text: String,
}

impl WorldEntry {
    pub fn new(kind: WorldKind, text: &str) -> Self {
        Self { kind: kind.key().to_string(), text: text.to_string() }
    }

    fn same(&self, other: &Self) -> bool {
        self.kind == other.kind && self.text.eq_ignore_ascii_case(&other.text)
    }
}

/// The user's edits: builders added and taken away, propositions marked as not advancing.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WorldEdits {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub added: Vec<WorldEntry>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<WorldEntry>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub held: Vec<String>,
}

impl WorldEdits {
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.held.is_empty()
    }

    /// Adds `entry` (bringing it back if it was taken away).
    pub fn add(&mut self, entry: WorldEntry) {
        self.removed.retain(|removed| !removed.same(&entry));
        if !self.added.iter().any(|added| added.same(&entry)) && !entry.text.trim().is_empty() {
            self.added.push(entry);
        }
    }

    /// Takes `entry` away (an added one is simply dropped).
    pub fn remove(&mut self, entry: WorldEntry) {
        let before = self.added.len();
        self.added.retain(|added| !added.same(&entry));
        if self.added.len() == before && !self.removed.iter().any(|removed| removed.same(&entry)) {
            self.removed.push(entry);
        }
    }

    /// Marks proposition `text` as not advancing the world, or advancing again.
    pub fn toggle_held(&mut self, text: &str) {
        match self.held.iter().position(|held| held == text) {
            Some(at) => _ = self.held.remove(at),
            None => self.held.push(text.to_string()),
        }
    }
}

/// One proposition and whether it advances the world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposition {
    pub text: String,
    pub advancing: bool,
}

/// A text's world, with the edits laid over it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TextWorld {
    pub builders: Vec<WorldEntry>,
    pub propositions: Vec<Proposition>,
}

impl TextWorld {
    /// The builders of `kind`.
    pub fn of(&self, kind: WorldKind) -> impl Iterator<Item = &WorldEntry> {
        self.builders.iter().filter(move |entry| entry.kind == kind.key())
    }
}

/// The world of `text` after `edits`.
pub fn text_world(text: &str, edits: &WorldEdits) -> TextWorld {
    let mut builders: Vec<WorldEntry> = builders(text).into_iter().filter(|entry| !edits.removed.iter().any(|removed| removed.same(entry))).collect();
    builders.extend(edits.added.iter().filter(|added| !builders.iter().any(|entry| entry.same(added))).cloned().collect::<Vec<_>>());
    let propositions = propositions(text).into_iter().map(|text| Proposition { advancing: !edits.held.contains(&text), text }).collect();
    TextWorld { builders, propositions }
}
