//! Likes, quotes and threadline replies.

use super::AppState;
use crate::domain::PostId;
use crate::error::{AppError, Result};

impl AppState {
    /// Whether a post with this id exists (index lookup, then linear scan).
    pub(super) fn post_exists(&self, post_id: &PostId) -> bool {
        self.post_position(post_id).is_some()
    }

    /// Submits a quoted thought referencing another thought with commentary and optional attachments.
    pub fn submit_quote(
        &mut self,
        target_post_id: &PostId,
        content: &str,
        link: Option<String>,
        img: Option<String>,
    ) -> Result<PostId> {
        let target_post_id = &self.action_target(target_post_id);
        if !self.post_exists(target_post_id) {
            return Err(AppError::DatabaseError(format!("Target post '{target_post_id}' not found")));
        }

        self.submit_post_with_attachments(
            content,
            link,
            img,
            None,
            Some(target_post_id.clone()),
        )
    }

    /// Submits a dialectic reply to a parent thought connecting them via threadlines.
    pub fn submit_reply(
        &mut self,
        parent_post_id: &PostId,
        content: &str,
        link: Option<String>,
        img: Option<String>,
    ) -> Result<PostId> {
        let parent_post_id = &self.action_target(parent_post_id);
        if !self.post_exists(parent_post_id) {
            return Err(AppError::DatabaseError(format!("Parent post '{parent_post_id}' not found")));
        }

        self.submit_post_with_attachments(
            content,
            link,
            img,
            Some(parent_post_id.clone()),
            None,
        )
    }

    /// The acting persona likes a post (the original of an instant repost), or takes its like
    /// back (U-60: each persona likes on its own), and persists it.
    pub fn toggle_like(&mut self, post_id: &PostId) {
        let post_id = &self.action_target(post_id);
        let Some(index) = self.post_position(post_id) else { return };
        let row = self.reactions.toggle_like(post_id, &self.active_profile_id, crate::time::now());
        let liked = row.count > 0;
        let post = &mut self.posts[index];
        post.likes = if liked { post.likes + 1 } else { post.likes.saturating_sub(1) };
        let likes = post.likes;
        self.engagement += 1;
        if let Some(ref db) = self.db {
            let _ = db.save_like(&row, likes);
        }
        if liked {
            self.note_change(crate::domain::rules::Happening::Liked, post_id); // if-then posts
        }
    }

    /// Whether the acting persona likes the post (the original of an instant repost).
    pub fn is_liked(&self, post_id: &PostId) -> bool {
        self.reactions.liked_by(&self.action_target(post_id), &self.active_profile_id)
    }

    /// Whether the acting persona has reposted the post (the original of an instant repost). What
    /// pressing Repost undoes, so it matches [`Self::repost`]'s own check.
    pub fn is_reposted(&self, post_id: &PostId) -> bool {
        let target = self.action_target(post_id);
        let profile = &self.active_profile_id;
        self.posts.iter().any(|post| &post.author_id == profile && post.repost_id.as_ref() == Some(&target))
    }
}
