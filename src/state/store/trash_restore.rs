//! Putting a trashed item back (U-09): its posts return to the timeline at their moment, with
//! the reply and repost counters they held and their reactions; a document returns to the
//! vault with its catalogue record. Something that is already back is left as it is.

use super::AppState;
use crate::domain::reaction::Reaction;
use crate::domain::trash::TrashPayload;
use crate::domain::{GroundingDocument, Post};
use crate::error::Result;

impl AppState {
    /// Puts `posts` (the post, then its instant reposts) and their `reactions` back.
    pub(super) fn put_posts_back(&mut self, posts: &[Post], reactions: &[Reaction]) -> Result<()> {
        let fresh: Vec<Post> = posts.iter().filter(|post| self.get_post(&post.id).is_none()).cloned().collect();
        let counted = posts.first().filter(|first| fresh.iter().any(|post| post.id == first.id)).cloned(); // only a post that was gone
        if fresh.is_empty() {
            return Ok(());
        }
        if let Some(ref db) = self.db {
            db.save_posts(fresh.clone())?;
        }
        for post in fresh {
            let at = self.posts.iter().position(|kept| kept.created_at < post.created_at).unwrap_or(self.posts.len());
            self.insert_post_at(at, post);
        }
        if let Some(first) = counted {
            self.take_counters_back(&first);
        }
        for row in reactions {
            self.reactions.put(row.clone());
            if let Some(ref db) = self.db {
                db.save_reaction(row)?;
            }
        }
        Ok(())
    }

    /// Counts `post` again on the post it answers, or on the post it reposts.
    fn take_counters_back(&mut self, post: &Post) {
        if let Some(parent) = post.reply_to_id.clone() {
            self.increment_replies_count(&parent);
        }
        let Some(target) = post.repost_id.clone().filter(|_| post.content.is_empty()) else { return };
        let Some(position) = self.post_position(&target) else { return };
        let reposted = &mut self.posts[position];
        reposted.reposts_count += 1;
        reposted.is_reposted = true;
        let count = reposted.reposts_count;
        if let Some(ref db) = self.db {
            let _ = db.update_post_repost(&target, count, true);
        }
    }

    /// Puts `document` back in the vault, at its moment.
    pub(super) fn put_document_back(&mut self, document: &GroundingDocument) -> Result<()> {
        if self.documents.iter().any(|doc| doc.id == document.id) {
            return Ok(());
        }
        if let Some(ref db) = self.db {
            db.save_document(document)?;
        }
        let at = self.documents.iter().position(|kept| kept.created_at < document.created_at).unwrap_or(self.documents.len());
        self.documents.insert(at, document.clone());
        self.sync_network_counts();
        Ok(())
    }

    /// Deletes the kept original file `original` of an imported document deleted for good,
    /// unless another document (in the vault or the Trash) still comes from it.
    pub(super) fn forget_import_original(&self, original: &str) {
        let trashed_from_it = |payload: &TrashPayload| matches!(payload, TrashPayload::Document { document } if document.record.provenance.original == original);
        let shared = self.documents.iter().any(|doc| doc.record.provenance.original == original) || self.trash.iter().filter(|item| trashed_from_it(&item.payload)).count() > 1;
        if !original.is_empty() && !shared {
            let _ = std::fs::remove_file(self.media_dir().join(crate::import::apply::IMPORTS_DIR_NAME).join(original));
        }
    }
}
