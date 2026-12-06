//! Property edges: `(from, key, to)` for any set of posts, for the Mind Graph and for any
//! canvas that draws posts with labelled connections between them.

use super::all_properties;
use crate::domain::{Post, PostId};
use std::collections::HashSet;

/// One property as an edge: the post that has it, its key, and the post it points at.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PropertyEdge {
    pub from: PostId,
    pub key: String,
    pub to: PostId,
}

/// The property edges of `posts` (own properties and annotations), in the posts' order and
/// each list's order, without repeats. With `among`, only edges whose target is one of `posts`.
pub fn property_edges<'a>(posts: impl IntoIterator<Item = &'a Post>, among: bool) -> Vec<PropertyEdge> {
    let posts: Vec<&Post> = posts.into_iter().collect();
    let ids: HashSet<&PostId> = posts.iter().map(|post| &post.id).collect();
    let mut seen = HashSet::new();
    let mut edges = Vec::new();
    for post in posts {
        for property in all_properties(post) {
            if among && !ids.contains(&property.value) {
                continue;
            }
            let edge = PropertyEdge { from: post.id.clone(), key: property.key.clone(), to: property.value.clone() };
            if seen.insert(edge.clone()) {
                edges.push(edge);
            }
        }
    }
    edges
}
