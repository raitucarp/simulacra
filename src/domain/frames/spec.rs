//! What a frame post keeps in its `kind_json`: the tool, the posts linked in as pieces, the
//! links drawn between pieces and the tool's own settings. Field names are persisted: never
//! rename one. Everything reads leniently: a field this version cannot read keeps its
//! default, so a frame always loads (frames saved before links existed read with none).

use super::links::PieceLink;
use super::place::{lenient_place, Place};
use super::tool::ToolKey;
use crate::domain::PostId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// An existing post placed on the board (a link: the post itself is not copied or changed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameLink {
    pub post: PostId,
    #[serde(default, deserialize_with = "lenient_place")]
    pub place: Place,
}

/// A frame: a question worked through with one thinking tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameSpec {
    pub tool: ToolKey,
    /// The post the frame was started about, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<PostId>,
    /// Existing posts linked in as pieces, in the order they were added.
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "lenient_list")]
    pub links: Vec<FrameLink>,
    /// Arrows drawn between pieces (map-shaped tools: signed causes, labelled relations).
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "lenient_list")]
    pub edges: Vec<PieceLink>,
    /// The tool's own settings and data (decision-table weights and scores, where concept-map
    /// pieces sit, Zwicky picks, a mode such as five whys), by name. Each tool reads its own
    /// names and ignores the rest.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub data: BTreeMap<String, serde_json::Value>,
}

impl FrameSpec {
    /// A new, empty frame using `tool`.
    pub fn new(tool: ToolKey, about: Option<PostId>) -> Self {
        Self { tool, about, links: Vec::new(), edges: Vec::new(), data: BTreeMap::new() }
    }

    /// The link of `post`, if it is linked in.
    pub fn link(&self, post: &PostId) -> Option<&FrameLink> {
        self.links.iter().find(|link| &link.post == post)
    }

    /// One of the tool's settings, read as `T` (`None` when absent or unreadable).
    pub fn setting<T: serde::de::DeserializeOwned>(&self, name: &str) -> Option<T> {
        self.data.get(name).and_then(|value| serde_json::from_value(value.clone()).ok())
    }

    /// Stores one of the tool's settings.
    pub fn set_setting<T: Serialize>(&mut self, name: &str, value: &T) {
        if let Ok(value) = serde_json::to_value(value) {
            self.data.insert(name.to_string(), value);
        }
    }
}

/// The entries that read; a damaged one is dropped rather than losing the frame.
fn lenient_list<'de, D: serde::Deserializer<'de>, T: serde::de::DeserializeOwned>(deserializer: D) -> Result<Vec<T>, D::Error> {
    let values = match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::Array(values) => values,
        _ => Vec::new(),
    };
    Ok(values.into_iter().filter_map(|value| serde_json::from_value(value).ok()).collect())
}

/// The frame a post's `kind_json` holds; a frame that cannot be read is kept as an empty
/// Eisenhower frame so its post is never lost.
pub fn spec_from_json(json: &str) -> FrameSpec {
    serde_json::from_str(json).unwrap_or_else(|_| FrameSpec::new(ToolKey::Eisenhower, None))
}
