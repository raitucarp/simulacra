//! Immutable posts: with the setting on (Settings ▸ Writing) or a post locked by its author,
//! every change of a post is a new version and the post is retracted, never deleted. The
//! retraction and taking it back are versions too (`version_marks`).

use super::{require_persona, AppState};
use crate::domain::{Post, PostId};
use crate::error::{AppError, Result};

impl AppState {
    /// Whether every post is immutable (Settings ▸ Writing).
    pub fn immutable_everywhere(&self) -> bool {
        self.preferences().writing.immutable_posts
    }

    /// Whether `post` is immutable: by the setting, or locked by its author.
    pub fn is_immutable(&self, post: &Post) -> bool {
        self.immutable_everywhere() || post.extras.immutable
    }

    /// Whether the post `id` is immutable (`false` when it is not listed).
    pub fn is_immutable_post(&self, id: &PostId) -> bool {
        self.get_post(id).is_some_and(|post| self.is_immutable(post))
    }

    /// Locks the user's own post `id` (`on`), so every change is a new version, or unlocks it.
    /// `Ok(false)` when it already was.
    pub fn set_post_immutable(&mut self, id: &PostId, on: bool) -> Result<bool> {
        let position = self.post_position(id).ok_or_else(|| AppError::DatabaseError(format!("post '{id}' not found")))?;
        require_persona(self.author_of(&self.posts[position]))?;
        if self.posts[position].extras.immutable == on {
            return Ok(false);
        }
        self.posts[position].extras.immutable = on;
        if let Some(ref db) = self.db {
            db.save_post(&self.posts[position])?;
        }
        Ok(true)
    }
}
