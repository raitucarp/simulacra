//! Deleting a trashed network (or the example content) for good, in one transaction: the item,
//! what was kept about its posts and documents (earlier versions, the meaning index,
//! reactions), its agents' beliefs, and the rows only its networks read (review cards and
//! answers, learning, collections and the network's own Trash). A network that exists again is
//! never touched.

use super::{db_err, Database};
use crate::domain::trash::{TrashBundle, TrashPayload};
use crate::domain::NetworkId;
use crate::error::Result;
use rusqlite::params;

/// The rows only network `?1` reads.
const DELETE_NETWORK_ROWS: &[&str] = &[
    "DELETE FROM review_log WHERE network_id = ?1",
    "DELETE FROM review_items WHERE network_id = ?1",
    "DELETE FROM learning_goals WHERE network_id = ?1",
    "DELETE FROM learning_tutor_sessions WHERE network_id = ?1",
    "DELETE FROM learning_palaces WHERE network_id = ?1",
    "DELETE FROM collection_items WHERE collection_id IN (SELECT id FROM collections WHERE network_id = ?1)",
    "DELETE FROM collection_documents WHERE collection_id IN (SELECT id FROM collections WHERE network_id = ?1)",
    "DELETE FROM collections WHERE network_id = ?1",
];
/// What agent `?1` came to believe.
const DELETE_AGENT_ROWS: &[&str] = &[
    "DELETE FROM belief_revisions WHERE agent_id = ?1",
    "DELETE FROM agent_beliefs WHERE agent_id = ?1",
    "DELETE FROM belief_settings WHERE agent_id = ?1",
];
const NETWORK_EXISTS: &str = "SELECT COUNT(*) FROM networks WHERE id = ?1";
const PROFILE_EXISTS: &str = "SELECT COUNT(*) FROM profiles WHERE id = ?1";

impl Database {
    /// Deletes item `id` and every trace of `bundle` for good, all or nothing.
    pub fn purge_bundle(&self, id: &str, bundle: &TrashBundle) -> Result<()> {
        let transaction = self.conn.unchecked_transaction().map_err(db_err)?;
        self.delete_trash_item(id)?;
        bundle.posts.iter().try_for_each(|post| self.purge_post_traces(&post.id))?;
        bundle.documents.iter().try_for_each(|doc| self.purge_document_traces(&doc.id))?;
        for profile in &bundle.profiles {
            if !self.exists(PROFILE_EXISTS, profile.id.as_str())? {
                self.run_each(DELETE_AGENT_ROWS, profile.id.as_str())?;
            }
        }
        for network in &bundle.networks {
            if !self.exists(NETWORK_EXISTS, network.id.as_str())? {
                self.purge_network_rows(&network.id)?;
            }
        }
        transaction.commit().map_err(db_err)
    }

    /// The rows only network `id` reads, and its own Trash with what that kept.
    fn purge_network_rows(&self, id: &NetworkId) -> Result<()> {
        self.run_each(DELETE_NETWORK_ROWS, id.as_str())?;
        for item in self.load_trash()?.into_iter().filter(|item| &item.network_id == id && !item.is_bundle()) {
            self.delete_trash_item(&item.id)?;
            match &item.payload {
                TrashPayload::Post { posts, .. } => posts.iter().try_for_each(|post| self.purge_post_traces(&post.id))?,
                TrashPayload::Document { document } => self.purge_document_traces(&document.id)?,
                TrashPayload::Network { .. } | TrashPayload::Examples { .. } => {}
            }
        }
        Ok(())
    }

    fn run_each(&self, statements: &[&str], id: &str) -> Result<()> {
        statements.iter().try_for_each(|sql| self.conn.execute(sql, params![id]).map(|_| ()).map_err(db_err))
    }

    fn exists(&self, query: &str, id: &str) -> Result<bool> {
        let count: i64 = self.conn.query_row(query, params![id], |row| row.get(0)).map_err(db_err)?;
        Ok(count > 0)
    }
}
