//! The Text studio in the store: a post keeps its studio (stack, world edits, cached agent
//! answers) in its extras, saved as it is (never a new version); "Apply" bakes shaped text in
//! as a new version of the user's own post, or as a new post of the user's quoting an agent's.

use super::AppState;
use crate::domain::post::MadeWithAi;
use crate::domain::text_ops::TextStudio;
use crate::domain::PostId;
use crate::error::{AppError, Result};
use jiff::Timestamp;

/// A post the Text studio place offers: its first words and how many modifiers it keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudioPostRow {
    pub id: PostId,
    pub excerpt: String,
    pub modifiers: usize,
}

/// Characters of a row's excerpt.
const EXCERPT_CHARS: usize = 96;

/// Where baked text went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Baked {
    /// A new version of the post (`false`: the text did not change).
    Version(bool),
    /// A new post of the user's, quoting the agent's post.
    Quote(PostId),
}

impl AppState {
    /// Posts of the network the studio can open, the ones with a stack first, then the newest; at
    /// most `limit`. Sealed posts are left out.
    pub fn studio_rows(&self, limit: usize) -> Vec<StudioPostRow> {
        let modifiers = |post: &crate::domain::Post| post.extras.studio.as_ref().map_or(0, |studio| studio.stack.modifiers.len());
        let mut posts: Vec<_> = self.current_network_posts().filter(|post| !post.is_locked()).collect();
        posts.sort_by_key(|post| (std::cmp::Reverse(modifiers(post) > 0), std::cmp::Reverse(post.created_at)));
        let row = |post: &crate::domain::Post| StudioPostRow { id: post.id.clone(), excerpt: crate::domain::graph::excerpt(&post.content, EXCERPT_CHARS), modifiers: modifiers(post) };
        posts.into_iter().take(limit).map(row).collect()
    }

    /// The studio of post `id` (empty when it has none).
    pub fn text_studio(&self, id: &PostId) -> TextStudio {
        self.get_post(id).and_then(|post| post.extras.studio.as_deref().cloned()).unwrap_or_default()
    }

    /// Keeps `studio` on post `id`. Refused for a locked post (the stack would echo its text).
    pub fn save_text_studio(&mut self, id: &PostId, studio: TextStudio) -> Result<()> {
        let position = self.post_position(id).ok_or_else(|| AppError::DatabaseError(format!("post '{id}' not found")))?;
        if self.posts[position].is_locked() {
            return Err(AppError::PostLocked);
        }
        self.posts[position].extras.studio = (!studio.is_empty()).then(|| Box::new(studio));
        match &self.db {
            Some(db) => db.save_post(&self.posts[position]),
            None => Ok(()),
        }
    }

    /// Bakes `text` in (the version noted `note`): a new version of the user's own post `id`, or, for an agent's post
    /// (never edited), a new post of the user's that quotes it. Text an agent rewrote keeps `made` (U-15).
    pub fn bake_text_studio(&mut self, id: &PostId, text: &str, (note, made): (&str, Option<MadeWithAi>), now: Timestamp) -> Result<Baked> {
        let post = self.get_post(id).ok_or_else(|| AppError::DatabaseError(format!("post '{id}' not found")))?;
        if post.is_locked() {
            return Err(AppError::PostLocked);
        }
        if self.author_of(post).is_human_persona() {
            let edit = super::PostEdit { note: note.to_string(), ..super::PostEdit::text(text) };
            let baked = self.edit_post_version(id, &edit, now)?.is_some();
            self.mark_made(id, made.filter(|_| baked))?;
            return Ok(Baked::Version(baked));
        }
        let quote = self.submit_quote(id, text, None, None)?;
        self.mark_made(&quote, made)?;
        Ok(Baked::Quote(quote))
    }

    /// Records that AI wrote (some of) post `id` (nothing when `made` is `None`).
    fn mark_made(&mut self, id: &PostId, made: Option<MadeWithAi>) -> Result<()> {
        let (Some(made), Some(position)) = (made, self.post_position(id)) else { return Ok(()) };
        self.posts[position].extras.made = Some(Box::new(made));
        match &self.db {
            Some(db) => db.save_post(&self.posts[position]),
            None => Ok(()),
        }
    }
}
