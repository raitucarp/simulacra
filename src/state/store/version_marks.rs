//! Versions that are more than an edit: retracting an immutable post and taking it back, and
//! bringing an older version back as a new one (never by dropping a version). Each keeps its
//! mark ([`VersionMark`]) so the Versions place can tell them apart.

use super::post_versions::{next_version, VersionStep};
use super::{require_persona, AppState};
use crate::domain::data::history::{edited_post, is_real_edit, Bump, PostRecord, Revision, RevisionId, VersionMark};
use crate::domain::post::correction::{clean_reason, Correction, CorrectionKind};
use crate::domain::{Post, PostId};
use crate::error::{AppError, Result};
use jiff::Timestamp;

fn missing(id: &PostId) -> AppError {
    AppError::DatabaseError(format!("post '{id}' not found"))
}

impl AppState {
    /// The user's own post `id`, unless it is sealed (X2).
    fn own_open_post(&self, id: &PostId) -> Result<Post> {
        let post = self.get_post(id).cloned().ok_or_else(|| missing(id))?;
        require_persona(self.author_of(&post))?;
        if post.is_locked() {
            return Err(AppError::PostLocked);
        }
        Ok(post)
    }

    /// Shows `edited` as the version after `step`, marked `mark`, keeping the version it showed.
    pub(super) fn commit_marked_version(&mut self, mut edited: Post, step: VersionStep<'_>, mark: VersionMark, revisions: &[Revision], now: Timestamp) -> Result<Revision> {
        let current = self.get_post(&edited.id).ok_or_else(|| missing(&edited.id))?;
        let kept = next_version(current, &mut edited, step, revisions, now);
        if let Some(head) = edited.extras.head.as_mut() {
            head.mark = Some(mark);
        }
        edited.extras.todo_state = current.extras.todo_state.carried(&current.content, &edited.content);
        if let Some(ref db) = self.db {
            db.commit_post_version(edited.clone(), kept.clone(), None)?;
        }
        self.replace_post_body(edited);
        Ok(kept)
    }

    /// Retracts the user's post `id` because of `reason` with a new major version: the text
    /// stays, struck through, and the version before is kept.
    pub fn retract_as_version(&mut self, id: &PostId, reason: &str, now: Timestamp) -> Result<Correction> {
        let post = self.own_open_post(id)?;
        let reason = clean_reason(reason).ok_or(AppError::EmptyContent)?;
        let told = post.extras.correction.as_ref().map(|c| c.told.clone()).unwrap_or_default();
        let correction = Correction { kind: CorrectionKind::Retracted, reason: reason.clone(), at: now, told };
        let mut edited = post;
        edited.extras.correction = Some(Box::new(correction.clone()));
        let revisions = self.post_revisions(id);
        self.commit_marked_version(edited, VersionStep { bump: Bump::Major, note: reason, base: None }, VersionMark::Retracted, &revisions, now)?;
        Ok(correction)
    }

    /// Takes the retraction of the user's post `id` back with a new major version (the
    /// retracted version stays). `Ok(None)` when it carries no retraction.
    pub fn unretract_as_version(&mut self, id: &PostId, now: Timestamp) -> Result<Option<Revision>> {
        let mut edited = self.own_open_post(id)?;
        if edited.extras.correction.as_ref().is_none_or(|c| c.kind != CorrectionKind::Retracted) {
            return Ok(None);
        }
        edited.extras.correction = None;
        let revisions = self.post_revisions(id);
        self.commit_marked_version(edited, VersionStep { bump: Bump::Major, note: String::new(), base: None }, VersionMark::Unretracted, &revisions, now).map(Some)
    }

    /// Brings the kept version `revision` of the user's post `id` back as a new version, with
    /// `note`; every version stays. `Ok(None)` when its text and look are the ones shown.
    pub fn restore_as_new_version(&mut self, id: &PostId, revision: &RevisionId, note: &str, now: Timestamp) -> Result<Option<Revision>> {
        let post = self.own_open_post(id)?;
        let revisions = self.post_revisions(id);
        let source = revisions.iter().find(|r| &r.id == revision).ok_or_else(|| AppError::DatabaseError(format!("version '{}' not found", revision.as_str())))?;
        let mut edited = edited_post(&post, &source.content);
        if let Some(record) = PostRecord::parse(&source.record_json) {
            record.apply(&mut edited);
        }
        if !is_real_edit(&post.content, &edited.content) && PostRecord::of(&post) == PostRecord::of(&edited) {
            return Ok(None);
        }
        let step = VersionStep { bump: Bump::between(&post.content, &edited.content), note: note.to_string(), base: None };
        self.commit_marked_version(edited, step, VersionMark::Restored, &revisions, now).map(Some)
    }
}
