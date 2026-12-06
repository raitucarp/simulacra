//! [`TextStudio`]: what a post keeps of its studio (in its extras): the live modifier stack,
//! the edits to its text world, and the agents' answers by input hash.

use super::lens::world::WorldEdits;
use super::run::{run_stack, StackRun};
use super::stack::ModifierStack;
use serde::{Deserialize, Serialize};

/// Most agent answers kept per post (the oldest go first).
pub const MAX_CACHED: usize = 24;

/// One cached agent answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedText {
    pub hash: String,
    pub text: String,
}

/// A post's studio.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TextStudio {
    #[serde(skip_serializing_if = "ModifierStack::is_empty")]
    pub stack: ModifierStack,
    #[serde(skip_serializing_if = "WorldEdits::is_empty")]
    pub world: WorldEdits,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cache: Vec<CachedText>,
}

impl TextStudio {
    /// Whether there is nothing to keep (the post's extras then leave it out).
    pub fn is_empty(&self) -> bool {
        self.stack.is_empty() && self.world.is_empty() && self.cache.is_empty()
    }

    /// The cached answer for `hash`.
    pub fn cached(&self, hash: &str) -> Option<String> {
        self.cache.iter().find(|entry| entry.hash == hash).map(|entry| entry.text.clone())
    }

    /// Keeps `text` as the answer for `hash` (the newest last, at most [`MAX_CACHED`]).
    pub fn remember(&mut self, hash: &str, text: &str) {
        self.cache.retain(|entry| entry.hash != hash);
        self.cache.push(CachedText { hash: hash.to_string(), text: text.to_string() });
        let excess = self.cache.len().saturating_sub(MAX_CACHED);
        self.cache.drain(..excess);
    }

    /// The live stack applied to `text`.
    pub fn run(&self, text: &str) -> StackRun {
        run_stack(&self.stack.modifiers, text, &|hash| self.cached(hash))
    }
}
