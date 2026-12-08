//! Changing a property list (add, replace, remove, move), the rules each change keeps, and
//! reading a stored list leniently.

use super::{clean_key, PostProperty};
use crate::domain::PostId;
use serde::de::Deserializer;
use serde::Deserialize;

/// Most properties one list holds.
pub const MAX_PROPERTIES: usize = 64;
/// Longest note of a property, in characters.
pub const MAX_NOTE_CHARS: usize = 140;

/// One change of a post's properties.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyEdit {
    /// Appends a property.
    Add(PostProperty),
    /// Puts a property in place of the one at this index.
    Replace(usize, PostProperty),
    Remove(usize),
    /// Moves the property at `from` to `to` (both indices of the list as it stands).
    Move { from: usize, to: usize },
}

/// Why a change of the properties was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyProblem {
    EmptyKey,
    NoteTooLong,
    /// The same key already points at the same post.
    Duplicate,
    /// A post cannot be its own property.
    SelfReference,
    /// The value is not a post of the vault (or it is locked).
    MissingPost,
    /// No property at that index.
    NoSuchEntry,
    TooMany,
    /// The post is locked: its properties cannot change.
    Locked,
    /// The vault refused to save.
    Failed(String),
}

impl PropertyProblem {
    /// Stable key (locale keys `properties.problem.<key>`).
    pub fn key(&self) -> &'static str {
        match self {
            Self::EmptyKey => "empty_key",
            Self::NoteTooLong => "note_too_long",
            Self::Duplicate => "duplicate",
            Self::SelfReference => "self_reference",
            Self::MissingPost => "missing_post",
            Self::NoSuchEntry => "no_such_entry",
            Self::TooMany => "too_many",
            Self::Locked => "locked",
            Self::Failed(_) => "failed",
        }
    }
}

/// `property` cleaned and checked against `list` (leaving out the entry at `replacing`).
fn checked(list: &[PostProperty], property: &PostProperty, owner: &PostId, replacing: Option<usize>) -> Result<PostProperty, PropertyProblem> {
    let property = PostProperty { key: clean_key(&property.key), ..property.clone() }.with_note(property.note.as_deref().unwrap_or_default());
    if property.key.is_empty() {
        return Err(PropertyProblem::EmptyKey);
    }
    if property.note.as_ref().is_some_and(|note| note.chars().count() > MAX_NOTE_CHARS) {
        return Err(PropertyProblem::NoteTooLong);
    }
    if &property.value == owner {
        return Err(PropertyProblem::SelfReference);
    }
    let same = |(at, kept): &(usize, &PostProperty)| Some(*at) != replacing && kept.key == property.key && kept.value == property.value;
    if list.iter().enumerate().any(|entry| same(&entry)) {
        return Err(PropertyProblem::Duplicate);
    }
    Ok(property)
}

/// Applies `edit` to `list`, the properties of the post `owner`; the list is unchanged when refused.
pub fn apply_edit(list: &mut Vec<PostProperty>, edit: &PropertyEdit, owner: &PostId) -> Result<(), PropertyProblem> {
    match edit {
        PropertyEdit::Add(property) => {
            if list.len() >= MAX_PROPERTIES {
                return Err(PropertyProblem::TooMany);
            }
            let property = checked(list, property, owner, None)?;
            list.push(property);
        }
        PropertyEdit::Replace(at, property) => {
            let property = checked(list, property, owner, Some(*at))?;
            *list.get_mut(*at).ok_or(PropertyProblem::NoSuchEntry)? = property;
        }
        PropertyEdit::Remove(at) => {
            if *at >= list.len() {
                return Err(PropertyProblem::NoSuchEntry);
            }
            list.remove(*at);
        }
        PropertyEdit::Move { from, to } => {
            if *from >= list.len() || *to >= list.len() {
                return Err(PropertyProblem::NoSuchEntry);
            }
            let moved = list.remove(*from);
            list.insert(*to, moved);
        }
    }
    Ok(())
}

/// A stored list read leniently: anything but a list reads as empty, and an entry that does
/// not read as a property (or has no key) is dropped.
pub fn lenient_list<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<PostProperty>, D::Error> {
    let value = Option::<serde_json::Value>::deserialize(deserializer)?;
    let Some(serde_json::Value::Array(items)) = value else { return Ok(Vec::new()) };
    let read = items.into_iter().filter_map(|item| serde_json::from_value::<PostProperty>(item).ok());
    Ok(read.map(|property| PostProperty { key: clean_key(&property.key), ..property }).filter(|property| !property.key.is_empty() && !property.value.as_str().is_empty()).collect())
}

/// The properties a version kept, read leniently (`None` when it kept none).
pub fn lenient_kept<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Vec<PostProperty>>, D::Error> {
    let list = lenient_list(deserializer)?;
    Ok((!list.is_empty()).then_some(list))
}
