//! Publications in the store: publication posts are kept here, off the timeline (so out of
//! the feed, the post index, Insights and the agents' context), like rules. A search and a
//! collection still find them ([`AppState::post_or_rule`]).
//!
//! - [`write`]: creating, arranging, renaming and deleting publications;
//! - [`source`]: the posts a publication's book reads, at their pinned versions.
//! - [`history`]: the text its versions follow (title and contents).

mod history;
mod source;
mod write;

#[cfg(test)]
mod tests;

use super::AppState;
use crate::domain::publish::PublicationSpec;
use crate::domain::{Post, PostId};

/// Every publication post, newest first.
#[derive(Debug, Clone, Default)]
pub struct PublicationShelf {
    posts: Vec<Post>,
}

impl PublicationShelf {
    pub(super) fn new(mut posts: Vec<Post>) -> Self {
        posts.sort_by_key(|post| std::cmp::Reverse(post.created_at));
        Self { posts }
    }

    /// The publication posts, newest first.
    pub fn posts(&self) -> &[Post] {
        &self.posts
    }

    pub fn get(&self, id: &PostId) -> Option<&Post> {
        self.posts.iter().find(|post| &post.id == id)
    }

    /// The publication `id` says.
    pub fn spec(&self, id: &PostId) -> Option<&PublicationSpec> {
        self.get(id).and_then(|post| post.kind.publication())
    }

    /// Each publication with its spec, newest first.
    pub fn all(&self) -> impl Iterator<Item = (&Post, &PublicationSpec)> {
        self.posts.iter().filter_map(|post| post.kind.publication().map(|spec| (post, spec)))
    }

    /// The publications holding post `id`.
    pub fn holding<'a>(&'a self, id: &'a PostId) -> impl Iterator<Item = &'a Post> + 'a {
        self.all().filter(move |(_, spec)| spec.contains(id)).map(|(post, _)| post)
    }
}

impl AppState {
    /// The active network's publications, newest first.
    pub fn network_publications(&self) -> impl Iterator<Item = (&Post, &PublicationSpec)> {
        self.publications.all().filter(|(post, _)| post.network_id == self.active_network_id)
    }
}
