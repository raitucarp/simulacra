//! Vault operations of the Trash (U-09): one startup read, queued writes.

use super::Vault;
use crate::domain::trash::TrashItem;
use crate::domain::PostId;
use crate::error::Result;

impl Vault {
    /// Queues keeping `item` in the Trash.
    pub fn save_trash_item(&self, item: &TrashItem) -> Result<()> {
        let item = item.clone();
        self.write(move |db| db.save_trash_item(&item))
    }

    /// Queues taking item `id` out of the Trash.
    pub fn delete_trash_item(&self, id: &str) -> Result<()> {
        let id = id.to_string();
        self.write(move |db| db.delete_trash_item(&id))
    }

    /// Queues deleting what is kept about the deleted document `id`.
    pub fn purge_document_traces(&self, id: &str) -> Result<()> {
        let id = id.to_string();
        self.write(move |db| db.purge_document_traces(&id))
    }

    /// Queues deleting what is kept about each of the deleted posts `ids`.
    pub fn purge_posts_traces(&self, ids: Vec<PostId>) -> Result<()> {
        self.write(move |db| ids.iter().try_for_each(|id| db.purge_post_traces(id)))
    }
}
