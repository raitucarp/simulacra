//! Publishing many posts at once (imports, captures): one batch write to the vault, one
//! splice into the timeline and one index rebuild (a few posts: an index update each) instead
//! of a write and index update each.

use super::AppState;
use crate::domain::{Post, PostId};
use crate::error::Result;

/// A batch this many times smaller than the timeline is indexed post by post; a larger one
/// rebuilds the index once.
const INCREMENTAL_RATIO: usize = 8;

impl AppState {
    /// A fresh unique post id (for posts built outside the store, such as imports).
    pub fn fresh_post_id() -> PostId {
        Self::new_post_id()
    }

    /// Publishes `posts`, given in reading order (oldest first, parents before replies), as
    /// the newest posts of the timeline. Reply counters inside the batch must already be set.
    pub fn publish_batch(&mut self, posts: Vec<Post>) -> Result<usize> {
        let count = posts.len();
        if count == 0 {
            return Ok(0);
        }
        if let Some(ref db) = self.db {
            db.save_posts(posts.clone())?;
        }
        if count * INCREMENTAL_RATIO < self.posts.len() {
            // A step of a long import (U-10): index the few new posts, not the whole timeline.
            posts.into_iter().for_each(|post| self.insert_post_at(0, post));
        } else {
            let mut timeline: Vec<Post> = posts.into_iter().rev().collect();
            timeline.append(&mut self.posts);
            self.posts = timeline;
            self.rebuild_indices();
        }
        self.sync_network_counts();
        Ok(count)
    }
}
