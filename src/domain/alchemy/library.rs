//! What the bench reads from the app: posts and their text, threads, collections, frames,
//! search, tags and an agent's posts. The state layer implements it; tests use a small fixture.

use crate::domain::PostId;

/// Read access to the user's posts for source nodes and the intertext lens.
pub trait Library {
    /// The text of post `id` (`None` for a missing or locked post).
    fn post_text(&self, id: &PostId) -> Option<String>;
    /// The name of the author of post `id`.
    fn speaker(&self, id: &PostId) -> Option<String>;
    /// The post `root` and its replies, in reading order.
    fn thread(&self, root: &PostId) -> Vec<PostId>;
    /// The posts filed in collection `id`, in order.
    fn collection(&self, id: &str) -> Vec<PostId>;
    /// The pieces on frame `id`'s board, in the order the board lists its places.
    fn frame(&self, id: &PostId) -> Vec<PostId>;
    /// The name of the place `piece` holds on frame `frame` ("Quick wins"), when it has one.
    fn piece_place(&self, _frame: &PostId, _piece: &PostId) -> Option<String> {
        None
    }
    /// The posts matching `query`.
    fn search(&self, query: &str) -> Vec<PostId>;
    /// The posts tagged `#tag`.
    fn tagged(&self, tag: &str) -> Vec<PostId>;
    /// The posts written by the agent `profile`.
    fn by_agent(&self, profile: &str) -> Vec<PostId>;
    /// Every readable post, for matching quotations (the intertext lens).
    fn corpus(&self) -> Vec<PostId>;
}

/// A library with nothing in it.
pub struct EmptyLibrary;

impl Library for EmptyLibrary {
    fn post_text(&self, _: &PostId) -> Option<String> {
        None
    }
    fn speaker(&self, _: &PostId) -> Option<String> {
        None
    }
    fn thread(&self, _: &PostId) -> Vec<PostId> {
        Vec::new()
    }
    fn collection(&self, _: &str) -> Vec<PostId> {
        Vec::new()
    }
    fn frame(&self, _: &PostId) -> Vec<PostId> {
        Vec::new()
    }
    fn search(&self, _: &str) -> Vec<PostId> {
        Vec::new()
    }
    fn tagged(&self, _: &str) -> Vec<PostId> {
        Vec::new()
    }
    fn by_agent(&self, _: &str) -> Vec<PostId> {
        Vec::new()
    }
    fn corpus(&self) -> Vec<PostId> {
        Vec::new()
    }
}
