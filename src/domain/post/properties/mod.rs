//! Post properties: structured attributes of a post whose value is another post, such as
//! `source: <post>`, `counterargument: <post>` or `next: <post>`. They are neither embeds nor
//! links in the text: an ordered list of `key → post` pairs kept in `extras.properties`, with
//! any number of values per key. Keys are free text; suggestions come from the keys already
//! used plus a starter set ([`STARTER_KEYS`]).
//!
//! On the user's own posts a change of the list is a new version of the post (see the store).
//! An agent's post is never edited, so the user's properties on it are kept as annotations
//! (`extras.annotations`), outside its versions. Both lists read leniently: an entry this
//! version cannot read is dropped instead of failing the post's extras.

mod edges;
mod keys;
mod list;
pub mod table;
#[cfg(test)]
mod tests;

pub use edges::{property_edges, PropertyEdge};
pub use keys::{clean_key, key_matches, starter_key, suggest_keys, StarterKey, MAX_KEY_CHARS, STARTER_KEYS};
pub use list::{apply_edit, lenient_kept, lenient_list, PropertyEdit, PropertyProblem, MAX_NOTE_CHARS, MAX_PROPERTIES};

use crate::domain::data::history::SemVer;
use crate::domain::{Post, PostId};
use serde::{Deserialize, Serialize};

/// One property: `key → value`, optionally pinned to a version of the value and with a note.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PostProperty {
    /// Lower case, single spaces (see [`clean_key`]).
    pub key: String,
    /// The post the property points at.
    pub value: PostId,
    /// The version of the value it refers to (`None`: whatever the value shows now).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_version: Option<SemVer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl PostProperty {
    /// `key → value`, unpinned and without a note; the key is cleaned.
    pub fn new(key: &str, value: PostId) -> Self {
        Self { key: clean_key(key), value, pinned_version: None, note: None }
    }

    /// The property pinned to `version` of its value.
    #[must_use]
    pub fn pinned(self, version: SemVer) -> Self {
        Self { pinned_version: Some(version), ..self }
    }

    /// The property with `note` (trimmed; empty means none).
    #[must_use]
    pub fn with_note(self, note: &str) -> Self {
        let note = note.trim();
        Self { note: (!note.is_empty()).then(|| note.to_string()), ..self }
    }
}

/// A property as a post shows it: the author's own, or the user's annotation on someone else's post.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownProperty {
    pub property: PostProperty,
    /// Kept as the user's annotation (an agent's post), not in the post's versions.
    pub annotation: bool,
}

/// Every property `post` shows: its own, then the user's annotations.
pub fn properties_of(post: &Post) -> Vec<ShownProperty> {
    let own = post.extras.properties.iter().map(|property| ShownProperty { property: property.clone(), annotation: false });
    let notes = post.extras.annotations.iter().map(|property| ShownProperty { property: property.clone(), annotation: true });
    own.chain(notes).collect()
}

/// Every property of `post`, own and annotated, without telling them apart.
pub fn all_properties(post: &Post) -> impl DoubleEndedIterator<Item = &PostProperty> {
    post.extras.properties.iter().chain(post.extras.annotations.iter())
}

/// Whether `post` has any property at all.
pub fn has_properties(post: &Post) -> bool {
    !post.extras.properties.is_empty() || !post.extras.annotations.is_empty()
}
