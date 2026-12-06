//! Post properties in the store. A change of the user's own post's properties is a patch
//! version of the post (the version it showed keeps its properties in its record); on a post
//! the user cannot edit (an agent's) the change is kept as the user's annotations, saved as
//! they are. Neither side of a property may be locked. Backlinks group the posts using a post
//! as a property value by key; [`AppState::property_edges_among`] gives any set of posts'
//! property edges for drawing.

use super::post_versions::VersionStep;
use super::AppState;
use crate::domain::data::history::{Bump, Revision};
use crate::domain::post::properties::{all_properties, apply_edit, property_edges, PropertyEdge, PropertyEdit, PropertyProblem};
use crate::domain::{Post, PostId};
use jiff::Timestamp;
use std::collections::HashMap;

/// How a change of properties was kept.
#[derive(Debug, Clone, PartialEq)]
pub enum PropertySave {
    /// A new version of the user's own post; the revision keeps the version it showed.
    Version(Revision),
    /// The user's annotations on a post they cannot edit.
    Annotation,
}

/// The posts using one post as the value of `key`, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyBacklinks {
    pub key: String,
    pub posts: Vec<PostId>,
}

impl AppState {
    /// Applies `edit` to the properties of post `id`: a new version of the user's own post,
    /// annotations on anyone else's.
    pub fn edit_properties(&mut self, id: &PostId, edit: &PropertyEdit, now: Timestamp) -> Result<PropertySave, PropertyProblem> {
        let post = self.get_post(id).ok_or(PropertyProblem::MissingPost)?;
        if post.is_locked() {
            return Err(PropertyProblem::Locked);
        }
        if let PropertyEdit::Add(property) | PropertyEdit::Replace(_, property) = edit {
            self.get_post(&property.value).filter(|target| !target.is_locked()).ok_or(PropertyProblem::MissingPost)?;
        }
        let own = self.author_of(post).is_human_persona();
        let mut edited = post.clone();
        apply_edit(if own { &mut edited.extras.properties } else { &mut edited.extras.annotations }, edit, id)?;
        self.index.listing_changed(); // the Mind Graph and listings show properties
        if !own {
            return self.save_annotations(edited);
        }
        let revisions = self.post_revisions(id);
        let step = VersionStep { bump: Bump::Patch, note: String::new(), base: None };
        self.commit_version(edited, step, &revisions, now).map(PropertySave::Version).map_err(|err| PropertyProblem::Failed(err.to_string()))
    }

    fn save_annotations(&mut self, edited: Post) -> Result<PropertySave, PropertyProblem> {
        let position = self.post_position(&edited.id).ok_or(PropertyProblem::MissingPost)?;
        self.posts[position].extras.annotations = edited.extras.annotations;
        if let Some(db) = &self.db {
            db.save_post(&self.posts[position]).map_err(|err| PropertyProblem::Failed(err.to_string()))?;
        }
        Ok(PropertySave::Annotation)
    }

    /// The active network's posts (never locked ones) using post `id` as a property value,
    /// grouped by key: the most used key first (ties by name), each group newest first.
    pub fn property_backlinks(&self, id: &PostId) -> Vec<PropertyBacklinks> {
        let mut groups: Vec<PropertyBacklinks> = Vec::new();
        let mut at: HashMap<String, usize> = HashMap::new();
        for post in self.current_network_posts().filter(|post| !post.is_locked()) {
            for property in all_properties(post).filter(|property| &property.value == id) {
                let group = *at.entry(property.key.clone()).or_insert_with(|| {
                    groups.push(PropertyBacklinks { key: property.key.clone(), posts: Vec::new() });
                    groups.len() - 1
                });
                if !groups[group].posts.contains(&post.id) {
                    groups[group].posts.push(post.id.clone());
                }
            }
        }
        groups.sort_by(|a, b| b.posts.len().cmp(&a.posts.len()).then_with(|| a.key.cmp(&b.key)));
        groups
    }

    /// Every key the active network's posts use, once per use (for suggestions).
    pub fn property_key_uses(&self) -> Vec<String> {
        self.current_network_posts().flat_map(|post| all_properties(post).map(|property| property.key.clone())).collect()
    }

    /// The keys used most recently (newest post first), at most `limit`, without repeats.
    pub fn recent_property_keys(&self, limit: usize) -> Vec<String> {
        let mut keys: Vec<String> = Vec::new();
        for key in self.current_network_posts().flat_map(|post| all_properties(post).rev().map(|property| property.key.clone())) {
            if keys.len() == limit {
                break;
            }
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        keys
    }

    /// The property edges `(from, key, to)` among the posts `ids` (both ends in the set), for
    /// any canvas that draws posts with labelled connections. Unknown ids are skipped.
    pub fn property_edges_among(&self, ids: &[PostId]) -> Vec<PropertyEdge> {
        property_edges(ids.iter().filter_map(|id| self.get_post(id)), true)
    }

    /// Every property edge going out of the posts `ids`, wherever it points.
    pub fn property_edges_from(&self, ids: &[PostId]) -> Vec<PropertyEdge> {
        property_edges(ids.iter().filter_map(|id| self.get_post(id)), false)
    }
}
