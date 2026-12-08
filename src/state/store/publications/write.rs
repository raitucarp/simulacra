//! Creating, arranging and deleting publications. A publication is a post of the publication
//! kind by the user's current identity in the active network; its text is its title (and
//! subtitle). Arranging or renaming it keeps the version it showed (its title and contents
//! as text, see [`AppState::publication_text`]); each publish records a release on it.

use super::super::version_stream::snapshot_version;
use super::super::{require_persona, AppState};
use crate::domain::post::PostKind;
use crate::domain::publish::{FormatKey, PublicationSpec, TargetKind};
use crate::domain::data::history::SemVer;
use crate::domain::{Post, PostId};
use crate::error::{AppError, Result};
use jiff::Timestamp;

fn missing(id: &PostId) -> AppError {
    AppError::DatabaseError(format!("publication '{id}' not found"))
}

/// The text of a publication post: its title, and its subtitle on a line of its own.
fn text_of(spec: &PublicationSpec) -> String {
    let title = if spec.meta.title.trim().is_empty() { "Untitled" } else { spec.meta.title.trim() };
    match spec.meta.subtitle.trim() {
        "" => title.to_string(),
        subtitle => format!("{title}\n{subtitle}"),
    }
}

impl AppState {
    /// Saves `spec` as a new publication post; returns its id.
    pub fn create_publication(&mut self, spec: PublicationSpec) -> Result<PostId> {
        let author = self.current_profile_or_err()?;
        require_persona(&author)?;
        let id = Self::new_post_id();
        let mut post = Post::create_with_attachments(id.clone(), self.active_network_id.clone(), author.id, &text_of(&spec), None, None, None, None, None)?;
        post.kind = PostKind::Publication(Box::new(spec));
        if let Some(db) = self.db.as_ref() {
            db.save_post(&post)?;
        }
        self.publications.posts.insert(0, post);
        Ok(id)
    }

    /// Changes publication `id` with `change` and saves it, keeping the version it showed when
    /// its title or contents changed.
    pub fn edit_publication(&mut self, id: &PostId, change: impl FnOnce(&mut PublicationSpec)) -> Result<()> {
        let position = self.publications.posts.iter().position(|post| &post.id == id).ok_or_else(|| missing(id))?;
        let mut post = self.publications.posts[position].clone();
        let before = self.history_text(&post);
        let PostKind::Publication(spec) = &mut post.kind else { return Err(missing(id)) };
        change(spec);
        post.content = text_of(spec);
        let after = self.history_text(&post);
        let kept = snapshot_version(&mut post, &before, &after, &self.post_revisions(id), crate::time::now());
        if let Some(db) = self.db.as_ref() {
            match &kept {
                Some(kept) => db.commit_post_version(post.clone(), kept.clone(), None)?,
                None => db.save_post(&post)?,
            }
        }
        self.publications.posts[position] = post;
        if kept.is_some() {
            self.index.listing_changed(); // the Versions stream lists it
        }
        Ok(())
    }

    /// Adds the posts `ids` (those not in it yet) to the end of publication `id`; how many.
    pub fn add_to_publication(&mut self, id: &PostId, ids: Vec<PostId>) -> Result<usize> {
        let mut added = 0;
        self.edit_publication(id, |spec| added = spec.add_posts(ids))?;
        Ok(added)
    }

    /// Records a publish of publication `id` as `format` to `place`; returns its version.
    pub fn record_release(&mut self, id: &PostId, target: TargetKind, format: FormatKey, place: &str, now: Timestamp) -> Result<SemVer> {
        let spec = self.publications.spec(id).ok_or_else(|| missing(id))?;
        let posts = spec.snapshot(&|post| self.shown_version(post));
        let mut version = SemVer::default();
        self.edit_publication(id, |spec| version = spec.record_release(posts, now, target, format, place))?;
        Ok(version)
    }

    /// Deletes publication `id` (its posts stay).
    pub fn delete_publication(&mut self, id: &PostId) -> Result<()> {
        let position = self.publications.posts.iter().position(|post| &post.id == id).ok_or_else(|| missing(id))?;
        if let Some(db) = self.db.as_ref() {
            db.delete_post_with_reposts(id)?;
        }
        self.publications.posts.remove(position);
        Ok(())
    }
}
