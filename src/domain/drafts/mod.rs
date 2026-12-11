//! Saved drafts (U-02): what the user was writing, kept in the vault so a crash, a quit or an
//! accidental close never loses it. One draft is kept per place it was written in: a new
//! thread, a reply to one post, a quote of one post, an edit of one post, the quick box on the
//! timeline and the journal editor. A newer draft of the same place replaces the older one.
//!
//! The shelf does not know what a draft holds: each writer stores its own snapshot as JSON
//! (the composer's thread, the journal's entry), so the store never depends on the interface.

#[cfg(test)]
mod tests;

use crate::domain::PostId;
use jiff::Timestamp;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The most drafts the shelf keeps; the one saved longest ago goes first.
pub const MAX_SAVED_DRAFTS: usize = 24;

/// Where a draft was being written.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "post", rename_all = "snake_case")]
pub enum DraftPlace {
    /// A new thread in the writing window.
    Thread,
    /// A reply to this post (keyed by its parent, so replies to two posts are two drafts).
    Reply(PostId),
    /// A quote of this post.
    Quote(PostId),
    /// An edit of this post.
    Edit(PostId),
    /// The quick box at the top of the timeline.
    Quick,
    /// The journal's entry editor.
    Journal,
}

/// One saved draft: where it was written, when it was saved and what it holds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedDraft {
    pub place: DraftPlace,
    pub saved_at: Timestamp,
    pub body: Value,
}

impl SavedDraft {
    /// The body read as `T`; `None` when it no longer has that shape.
    pub fn body_as<T: DeserializeOwned>(&self) -> Option<T> {
        serde_json::from_value(self.body.clone()).ok()
    }
}

/// Every saved draft, oldest first.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DraftShelf {
    drafts: Vec<SavedDraft>,
}

impl DraftShelf {
    /// Reads the shelf back; an entry that no longer parses is dropped, never fatal.
    pub fn from_json(raw: &str) -> Self {
        let entries: Vec<Value> = serde_json::from_str(raw).unwrap_or_default();
        Self { drafts: entries.into_iter().filter_map(|entry| serde_json::from_value(entry).ok()).collect() }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(&self.drafts).unwrap_or_else(|_| "[]".to_string())
    }

    /// The draft saved for `place`.
    pub fn get(&self, place: &DraftPlace) -> Option<&SavedDraft> {
        self.drafts.iter().find(|draft| &draft.place == place)
    }

    /// Keeps `body` for `place`, replacing what was kept there; past [`MAX_SAVED_DRAFTS`] the
    /// draft saved longest ago is dropped.
    pub fn put(&mut self, place: DraftPlace, body: Value, saved_at: Timestamp) {
        self.remove(&place);
        self.drafts.push(SavedDraft { place, saved_at, body });
        self.drafts.sort_by_key(|draft| draft.saved_at);
        let over = self.drafts.len().saturating_sub(MAX_SAVED_DRAFTS);
        self.drafts.drain(..over);
    }

    /// Forgets the draft of `place`; whether there was one.
    pub fn remove(&mut self, place: &DraftPlace) -> bool {
        let before = self.drafts.len();
        self.drafts.retain(|draft| &draft.place != place);
        self.drafts.len() != before
    }

    pub fn len(&self) -> usize {
        self.drafts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.drafts.is_empty()
    }
}
