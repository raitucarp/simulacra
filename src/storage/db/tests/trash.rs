//! The Trash (U-09): the v14 table, an item kept and read back after a reload, and an older
//! vault gaining the table.

use crate::domain::trash::{TrashItem, TrashPayload};
use crate::domain::{GroundingDocument, NetworkId};
use crate::storage::db::versions::LATEST_VERSION;
use crate::storage::db::Database;
use jiff::Timestamp;

fn item() -> TrashItem {
    let document = GroundingDocument::new("doc_trashed", NetworkId::new("net"), "Old notes", "Text kept in the Trash");
    TrashItem::document(document, Timestamp::from_second(1_765_000_000).expect("a moment"))
}

#[test]
fn a_trashed_item_survives_a_reload_and_leaves_when_taken_out() {
    let path = std::env::temp_dir().join(format!("simulacra-trash-{}.db", uuid::Uuid::new_v4()));
    let (db, kept) = (Database::open(&path).expect("db"), item());
    db.save_trash_item(&kept).expect("save");
    drop(db);
    let reopened = Database::open(&path).expect("reopen");
    let items = reopened.load_trash().expect("load");
    assert_eq!(items, vec![kept], "the whole item comes back");
    assert!(matches!(&items[0].payload, TrashPayload::Document { document } if document.content == "Text kept in the Trash"));
    reopened.delete_trash_item("doc_trashed").expect("take out");
    assert!(reopened.load_trash().expect("load").is_empty());
    drop(reopened);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn an_older_vault_gains_an_empty_trash() {
    let db = Database::in_memory().expect("db");
    db.conn.execute_batch("DROP TABLE trash; PRAGMA user_version = 13;").expect("a vault of version 13");
    db.init_schema().expect("migrates");
    assert_eq!(db.schema_version().expect("version"), LATEST_VERSION);
    assert!(LATEST_VERSION >= 14, "the Trash came with v14");
    assert!(db.load_trash().expect("load").is_empty());
    db.save_trash_item(&item()).expect("the table takes items");
    assert_eq!(db.load_trash().expect("load").len(), 1);
}

#[test]
fn deleting_a_document_for_good_drops_its_kept_versions() {
    let db = Database::in_memory().expect("db");
    db.conn.execute("INSERT INTO revisions (id, subject_kind, subject_id, saved_at, content) VALUES ('r1', 'document', 'doc_trashed', '2026-01-01T00:00:00Z', 'old')", []).expect("a version");
    db.purge_document_traces("doc_trashed").expect("purge");
    let left: i64 = db.conn.query_row("SELECT COUNT(*) FROM revisions WHERE subject_id = 'doc_trashed'", [], |row| row.get(0)).expect("count");
    assert_eq!(left, 0);
}
