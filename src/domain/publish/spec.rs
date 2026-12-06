//! What a publication says, stored as its post's `kind_json`. Field and key names are
//! persisted: never rename one.

use super::release::Release;
use super::template::TemplateKey;
use crate::domain::data::history::SemVer;
use crate::domain::document::keyed::keyed_enum;
use crate::domain::PostId;
use serde::{Deserialize, Serialize};

keyed_enum! {
    /// What an entry is to the text around it.
    EntryRole {
        Part => "part",
        Chapter => "chapter",
        Section => "section",
        Interlude => "interlude",
        Epigraph => "epigraph",
        FrontMatter => "front_matter",
        BackMatter => "back_matter",
    }
}

impl Default for EntryRole {
    fn default() -> Self {
        Self::Chapter
    }
}

impl EntryRole {
    /// Whether the entry's title is a heading of the outline (parts, chapters, sections).
    pub const fn is_heading(self) -> bool {
        matches!(self, Self::Part | Self::Chapter | Self::Section)
    }
}

/// What an entry holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryItem {
    /// A post, at the version it shows now or pinned to one.
    Post {
        id: PostId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        version: Option<SemVer>,
    },
    /// A break between entries.
    Separator,
    /// A few words written into the chain itself (an interlude or epigraph of its own).
    Note { text: String },
}

/// One link of the chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChainEntry {
    pub item: EntryItem,
    #[serde(default)]
    pub role: EntryRole,
    /// How deep it is nested: 0 at the top, each level at most one under the entry above.
    #[serde(default)]
    pub depth: u8,
}

impl ChainEntry {
    /// `id` as a chapter at the top level, at the version it shows.
    pub fn post(id: PostId) -> Self {
        Self { item: EntryItem::Post { id, version: None }, role: EntryRole::Chapter, depth: 0 }
    }

    pub fn post_id(&self) -> Option<&PostId> {
        match &self.item {
            EntryItem::Post { id, .. } => Some(id),
            _ => None,
        }
    }
}

/// Who and what the publication is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PubMeta {
    pub title: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub subtitle: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub author: String,
    /// A BCP 47 language tag (`en`, `pt-BR`).
    pub language: String,
    /// The cover picture: an illustration key or a file path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub licence: String,
}

/// A publication: its chain, metadata, template and releases.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PublicationSpec {
    pub entries: Vec<ChainEntry>,
    pub meta: PubMeta,
    pub template: TemplateKey,
    pub releases: Vec<Release>,
}

impl PublicationSpec {
    /// A new publication called `title`, in `language`.
    pub fn titled(title: &str, language: &str) -> Self {
        Self { meta: PubMeta { title: title.trim().to_string(), language: language.to_string(), ..PubMeta::default() }, ..Self::default() }
    }

    /// The posts of the chain, in order (each once).
    pub fn post_ids(&self) -> Vec<&PostId> {
        let mut seen = Vec::new();
        for id in self.entries.iter().filter_map(ChainEntry::post_id) {
            if !seen.contains(&id) {
                seen.push(id);
            }
        }
        seen
    }

    pub fn contains(&self, id: &PostId) -> bool {
        self.entries.iter().any(|entry| entry.post_id() == Some(id))
    }

    /// The latest release, if it was ever published.
    pub fn last_release(&self) -> Option<&Release> {
        self.releases.last()
    }
}
