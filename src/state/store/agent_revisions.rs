//! Agents revising their own thinking: an agent publishes a revised version of one of its own
//! posts with a changelog note in its voice; the version it replaces is kept, so the user sees
//! how the thought moved. Agents also draft the changelog note of a version that has none.

use super::post_versions::VersionStep;
use super::AppState;
use crate::domain::data::history::stream::clean_note;
use crate::domain::data::history::{edited_post, is_real_edit, Bump, Revision, RevisionId, VersionMark};
use crate::domain::post::correction::CorrectionKind;
use crate::domain::{first_thread_problem, Post, PostId, ProfileId};
use crate::error::{AppError, Result};
use jiff::{SignedDuration, Timestamp};

/// An agent rethinks a post of its own once it is at least this old.
pub const REVISE_AFTER: SignedDuration = SignedDuration::from_hours(24);
/// ... and not again within this long of its last revision.
pub const REVISE_COOLDOWN: SignedDuration = SignedDuration::from_hours(7 * 24);

fn missing(id: &PostId) -> AppError {
    AppError::DatabaseError(format!("post '{id}' not found"))
}

impl AppState {
    /// Publishes `content` as the revised version of agent's post `id`, with `note` (one line)
    /// as its changelog. Only an agent's own post is revised this way; `Ok(None)` when the text
    /// did not change.
    pub fn agent_revise_post(&mut self, id: &PostId, content: &str, note: &str, now: Timestamp) -> Result<Option<Revision>> {
        let post = self.get_post(id).cloned().ok_or_else(|| missing(id))?;
        if self.author_of(&post).is_human_persona() {
            return Err(AppError::DatabaseError(format!("post '{id}' is not an agent's")));
        }
        if post.is_locked() {
            return Err(AppError::PostLocked);
        }
        let content = content.trim();
        if content.is_empty() {
            return Err(AppError::EmptyContent);
        }
        if let Some(problem) = first_thread_problem(&[content], false) {
            return Err(AppError::DatabaseError(format!("{:?}", problem.issue)));
        }
        if !is_real_edit(&post.content, content) {
            return Ok(None);
        }
        let step = VersionStep { bump: Bump::between(&post.content, content), note: clean_note(note), base: None };
        let revisions = self.post_revisions(id);
        self.commit_marked_version(edited_post(&post, content), step, VersionMark::Revised, &revisions, now).map(Some)
    }

    /// Writes `note` (one line) as the changelog of the version `version` of post `id`, while
    /// that version is shown and has none (an agent drafted it). `Ok(false)` otherwise.
    pub fn set_head_note(&mut self, id: &PostId, version: &RevisionId, note: &str) -> Result<bool> {
        let position = self.post_position(id).ok_or_else(|| missing(id))?;
        let note = clean_note(note);
        let Some(head) = self.posts[position].extras.head.as_mut().filter(|head| &head.id == version && head.note.is_empty() && !note.is_empty()) else {
            return Ok(false);
        };
        head.note = note;
        if let Some(ref db) = self.db {
            db.save_post(&self.posts[position])?;
        }
        Ok(true)
    }

    /// The post `agent` would rethink on its own at `now`: one of its posts old enough, not
    /// revised lately, not sealed or retracted, that someone answered (the most answered).
    pub fn revisable_post(&self, agent: &ProfileId, now: Timestamp) -> Option<PostId> {
        let old_enough = |at: Timestamp| now.duration_since(at) >= REVISE_AFTER;
        let quiet = |post: &Post| post.extras.head.as_ref().and_then(|head| head.edited_at).is_none_or(|at| now.duration_since(at) >= REVISE_COOLDOWN);
        let retracted = |post: &Post| post.extras.correction.as_ref().is_some_and(|c| c.kind == CorrectionKind::Retracted);
        self.posts
            .iter()
            .filter(|post| &post.author_id == agent && post.network_id == self.active_network_id && post.replies_count > 0)
            .filter(|post| !post.content.trim().is_empty() && !post.is_locked() && !retracted(post) && old_enough(post.created_at) && quiet(post))
            .max_by(|a, b| a.replies_count.cmp(&b.replies_count).then_with(|| a.created_at.cmp(&b.created_at)))
            .map(|post| post.id.clone())
    }
}
