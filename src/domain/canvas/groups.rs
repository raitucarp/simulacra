//! Groups on a canvas: labelled regions that may nest, and the canvas's group lookups.
//! Field names are persisted: never rename one.

use super::geometry::BoardRect;
use super::spec::CanvasSpec;
use crate::domain::post::Tint;
use serde::{Deserialize, Serialize};

/// A labelled region; it may sit inside another group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanvasGroup {
    /// Unique within its canvas (shared with connection ids).
    pub id: u32,
    pub label: String,
    pub rect: BoardRect,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "crate::domain::post::lenient_tint")]
    pub tint: Option<Tint>,
    /// The group this one sits in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<u32>,
}

impl CanvasSpec {
    pub fn group(&self, id: u32) -> Option<&CanvasGroup> {
        self.groups.iter().find(|group| group.id == id)
    }

    /// How many groups `id` sits inside.
    pub fn group_depth(&self, id: u32) -> usize {
        std::iter::successors(self.group(id).and_then(|g| g.parent), |&parent| self.group(parent).and_then(|g| g.parent)).take(self.groups.len()).count()
    }

    /// Deletes group `id`; groups inside it move up to its parent. The cards stay.
    pub fn remove_group(&mut self, id: u32) {
        let parent = self.group(id).and_then(|group| group.parent);
        self.groups.retain(|group| group.id != id);
        for group in self.groups.iter_mut().filter(|group| group.parent == Some(id)) {
            group.parent = parent;
        }
    }
}
