//! The Trash (U-09): deleting one of the user's posts or vault documents moves it here whole
//! (see [`crate::domain::trash`]); it can be put back as it was, or deleted for good when the
//! Trash is emptied or its keeping period runs out (checked when the vault is opened).

use super::AppState;
use crate::domain::trash::{TrashItem, TrashPayload};
use crate::domain::{Post, PostId};
use crate::error::{AppError, Result};
use jiff::Timestamp;

fn missing(id: &str) -> AppError {
    AppError::DatabaseError(format!("'{id}' not found"))
}

impl AppState {
    /// The active network's Trash, newest first.
    pub fn trash_items(&self) -> impl Iterator<Item = &TrashItem> {
        self.trash.iter().filter(|item| item.network_id == self.active_network_id || item.is_bundle())
    }

    /// Moves post `id` to the Trash at `now`, with its instant reposts and its reactions; the
    /// counters it touched are released as a delete does. Immutable posts are never deleted.
    pub fn trash_post(&mut self, id: &PostId, now: Timestamp) -> Result<()> {
        let post = self.get_post(id).cloned().ok_or_else(|| missing(id.as_str()))?;
        if self.is_immutable(&post) {
            return Err(AppError::PostImmutable);
        }
        let reposts = self.posts.iter().filter(|p| p.repost_id.as_ref() == Some(id) && p.content.is_empty()).cloned();
        let posts: Vec<Post> = std::iter::once(post).chain(reposts).collect();
        let reactions = self.reactions.all_rows().filter(|row| &row.post_id == id).cloned().collect(); // with its likes (U-60)
        let item = TrashItem::post(posts, reactions, now).ok_or_else(|| missing(id.as_str()))?;
        self.keep_in_trash(item)?; // first: the Trash holds it before it goes
        let deleted = self.delete_post(id);
        self.let_go_unless(id.as_str(), deleted)
    }

    /// Moves vault document `id` to the Trash at `now`, with its catalogue record.
    pub fn trash_document(&mut self, id: &str, now: Timestamp) -> Result<()> {
        let document = self.documents.iter().find(|doc| doc.id == id).cloned().ok_or_else(|| missing(id))?;
        self.keep_in_trash(TrashItem::document(document, now))?; // first, as for a post
        let deleted = self.delete_document(id);
        self.let_go_unless(id, deleted)
    }

    fn keep_in_trash(&mut self, item: TrashItem) -> Result<()> {
        if let Some(ref db) = self.db {
            db.save_trash_item(&item)?;
        }
        self.trash.retain(|kept| kept.id != item.id);
        self.trash.insert(0, item);
        Ok(())
    }

    /// Puts item `id` back where it was; the item it was.
    pub fn restore_trashed(&mut self, id: &str) -> Result<TrashItem> {
        let position = self.trash.iter().position(|item| item.id == id).ok_or_else(|| missing(id))?;
        let item = self.trash[position].clone();
        match &item.payload {
            TrashPayload::Post { posts, reactions } => self.put_posts_back(posts, reactions)?,
            TrashPayload::Document { document } => self.put_document_back(document)?,
            TrashPayload::Network { bundle } | TrashPayload::Examples { bundle } => return self.put_bundle_back(&item.id, bundle).map(|()| item.clone()),
        }
        if let Some(ref db) = self.db {
            db.delete_trash_item(id)?;
        }
        self.trash.remove(position);
        Ok(item)
    }

    /// Deletes for good every item of the active network's Trash; how many there were.
    pub fn empty_trash(&mut self) -> Result<usize> {
        let doomed: Vec<TrashItem> = self.trash_items().cloned().collect();
        doomed.iter().try_for_each(|item| self.purge_trashed(item))?;
        Ok(doomed.len())
    }

    /// Deletes for good every item (of any network) whose keeping period is over at `now`.
    pub fn purge_expired_trash(&mut self, now: Timestamp) -> Result<usize> {
        let doomed: Vec<TrashItem> = self.trash.iter().filter(|item| item.is_expired(now)).cloned().collect();
        doomed.iter().try_for_each(|item| self.purge_trashed(item))?;
        Ok(doomed.len())
    }

    /// Deletes `item` for good, with what was kept about it.
    fn purge_trashed(&mut self, item: &TrashItem) -> Result<()> {
        if let Some(ref db) = self.db {
            db.delete_trash_item(&item.id)?;
            match &item.payload {
                TrashPayload::Post { posts, .. } => db.purge_posts_traces(posts.iter().map(|post| post.id.clone()).collect())?,
                TrashPayload::Document { document } => db.purge_document_traces(&document.id)?,
                TrashPayload::Network { bundle } | TrashPayload::Examples { bundle } => db.purge_bundle(&item.id, bundle.clone())?,
            }
        }
        self.forget_what_was_kept(item);
        self.trash.retain(|kept| kept.id != item.id);
        Ok(())
    }

    /// Takes item `id` back out of the Trash when `deleted` failed (the item is still live).
    fn let_go_unless(&mut self, id: &str, deleted: Result<()>) -> Result<()> {
        if deleted.is_err() {
            self.let_go_of(id);
        }
        deleted
    }

    fn let_go_of(&mut self, id: &str) {
        if let Some(ref db) = self.db {
            let _ = db.delete_trash_item(id);
        }
        self.trash.retain(|kept| kept.id != id);
    }

    /// Items whose post or document is still live (a delete that did not finish) leave the
    /// Trash, so emptying it never touches what is in use.
    pub(super) fn drop_live_trash(&mut self) {
        let live: Vec<String> = self.trash.iter().filter(|item| self.is_live(item)).map(|item| item.id.clone()).collect();
        live.iter().for_each(|id| self.let_go_of(id));
    }

    fn is_live(&self, item: &TrashItem) -> bool {
        match &item.payload {
            TrashPayload::Post { posts, .. } => posts.first().is_some_and(|post| self.get_post(&post.id).is_some()),
            TrashPayload::Document { document } => self.documents.iter().any(|doc| doc.id == document.id),
            TrashPayload::Network { bundle } | TrashPayload::Examples { bundle } => self.bundle_is_live(bundle),
        }
    }
}
