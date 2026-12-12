//! The Trash (U-09), created by the v14 migration: one row per deleted post or vault
//! document, with the whole item as JSON, so putting it back writes it as it was. Deleting it
//! for good also deletes what was kept about it: earlier versions, meaning index vectors and
//! (for a post) reactions.

use super::{collect_rows, db_err, parse_timestamp, Database};
use crate::domain::data::history::DOCUMENT_SUBJECT;
use crate::domain::embedding::OwnerKind;
use crate::domain::trash::{TrashItem, TrashPayload};
use crate::domain::NetworkId;
use crate::error::Result;
use crate::time::rfc3339;
use rusqlite::params;

/// v14: the trash table exists.
pub(super) const TRASH_VERSION: i64 = 14;

const CREATE_TRASH: &str = r#"
    CREATE TABLE IF NOT EXISTS trash (
        id TEXT PRIMARY KEY,
        network_id TEXT NOT NULL,
        kind TEXT NOT NULL,
        title TEXT NOT NULL,
        deleted_at TEXT NOT NULL,
        payload_json TEXT NOT NULL
    );
    CREATE INDEX IF NOT EXISTS idx_trash_deleted ON trash(deleted_at);
"#;

const UPSERT_ITEM: &str = "INSERT INTO trash (id, network_id, kind, title, deleted_at, payload_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT(id) DO UPDATE SET network_id = excluded.network_id, kind = excluded.kind, title = excluded.title, deleted_at = excluded.deleted_at, payload_json = excluded.payload_json";
const SELECT_ITEMS: &str = "SELECT id, network_id, title, deleted_at, payload_json FROM trash ORDER BY deleted_at DESC";
const DELETE_ITEM: &str = "DELETE FROM trash WHERE id = ?1";
const DELETE_DOCUMENT_REVISIONS: &str = "DELETE FROM revisions WHERE subject_kind = ?1 AND subject_id = ?2";
const DELETE_DOCUMENT_EMBEDDINGS: &str = "DELETE FROM embeddings WHERE owner_kind = ?1 AND owner_id = ?2";

type Row = (String, String, String, String, String);

impl Database {
    /// v13 → v14: creates the trash table.
    pub(super) fn migrate_trash(&self) -> Result<()> {
        self.conn.execute_batch(CREATE_TRASH).map_err(db_err)
    }

    /// Keeps `item` in the Trash.
    pub fn save_trash_item(&self, item: &TrashItem) -> Result<()> {
        let json = serde_json::to_string(&item.payload).map_err(db_err)?;
        let values = params![item.id, item.network_id.as_str(), item.kind_key(), item.title, rfc3339(item.deleted_at), json];
        self.conn.execute(UPSERT_ITEM, values).map_err(db_err).map(|_| ())
    }

    /// Takes item `id` out of the Trash (put back or deleted for good).
    pub fn delete_trash_item(&self, id: &str) -> Result<()> {
        self.conn.execute(DELETE_ITEM, [id]).map_err(db_err).map(|_| ())
    }

    /// Every item, newest first; one a newer version wrote that cannot be read is skipped.
    pub fn load_trash(&self) -> Result<Vec<TrashItem>> {
        let mut stmt = self.conn.prepare(SELECT_ITEMS).map_err(db_err)?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?))).map_err(db_err)?;
        Ok(collect_rows(rows)?.into_iter().filter_map(item_of).collect())
    }

    /// Deletes what is kept about the deleted document `id`: its earlier versions and its
    /// meaning index vectors.
    pub fn purge_document_traces(&self, id: &str) -> Result<()> {
        self.conn.execute(DELETE_DOCUMENT_REVISIONS, params![DOCUMENT_SUBJECT, id]).map_err(db_err)?;
        self.conn.execute(DELETE_DOCUMENT_EMBEDDINGS, params![OwnerKind::Document.key(), id]).map_err(db_err).map(|_| ())
    }
}

fn item_of((id, network, title, deleted_at, json): Row) -> Option<TrashItem> {
    let payload = serde_json::from_str::<TrashPayload>(&json).ok()?;
    Some(TrashItem { id, network_id: NetworkId::new(network), title, deleted_at: parse_timestamp(&deleted_at), payload })
}
