//! Posting feelings (M1): one post of kind [`PostKind::Feeling`] whose text is its emojis and
//! note, so search and the reply context read it as written. A feeling can wait for a moment
//! like any thread (U-05: the composer's schedule used to be ignored for it).

use super::{require_persona, AppState, ThreadAnchor, ThreadDraft};
use crate::domain::post::{PostKind, PostLifecycle};
use crate::domain::{Post, PostId};
use crate::error::{AppError, Result};
use jiff::Timestamp;

impl AppState {
    /// Publishes `feeling` (a [`PostKind::Feeling`]) as the current profile, replying to or
    /// quoting `anchor`'s post when given.
    pub fn submit_feeling(&mut self, feeling: PostKind, anchor: &ThreadAnchor) -> Result<PostId> {
        let post = self.build_feeling(feeling, anchor)?;
        let id = post.id.clone();
        self.commit_post(post)?;
        Ok(id)
    }

    /// Publishes `feeling` now, or holds it until `publish_at` (which must be after `now`).
    pub fn post_feeling(&mut self, feeling: PostKind, anchor: &ThreadAnchor, publish_at: Option<Timestamp>, now: Timestamp) -> Result<PostId> {
        let Some(at) = publish_at else { return self.submit_feeling(feeling, anchor) };
        if at <= now {
            return Err(AppError::ScheduleNotInFuture);
        }
        require_persona(&self.current_profile_or_err()?)?;
        let post = self.build_feeling(feeling, anchor)?;
        let id = post.id.clone();
        self.hold_scheduled(Post { lifecycle: PostLifecycle::scheduled(at), ..post })?;
        Ok(id)
    }

    /// The feeling post, validated as a one-post thread; nothing is stored.
    fn build_feeling(&self, feeling: PostKind, anchor: &ThreadAnchor) -> Result<Post> {
        let Some(text) = feeling.feeling_text() else { return Err(AppError::EmptyContent) };
        let mut posts = self.build_thread(&[ThreadDraft::text(text)], anchor)?;
        Ok(Post { kind: feeling, ..posts.remove(0) })
    }
}
