//! SQLite persistence layer for Simulacra.
//!
//! Stores network domains, profiles, thoughts/posts, likes, reactions, and settings locally.
//! `Database` is a single type whose `impl` blocks are spread across the sibling
//! modules by table (networks, profiles, posts, trending, settings, documents).

mod ai_usage; mod arena; // P12: the usage ledger
mod arena_schema;
mod beliefs;
mod catalogue;
mod data_schema;
mod restore;
mod revision_chain; mod revision_heads; // V3: version heads
mod revisions;
mod saved; // sb F2: history, bookmarks, collection items, restore
mod dismissed_seeds; mod faults; // U-11: forced write failures (tests, debug builds)
mod embeddings;
mod embeddings_schema;
mod learning;
mod learning_schema;
mod journal;
mod journal_schema; mod journey; mod journey_schema; // WS4
pub mod location;
mod media;
mod media_schema;
mod migrate;
mod networks;
mod post_batch;
mod post_delete;
mod post_row;
mod post_updates;
mod posts;
mod posts_fts; mod revisions_fts; // Q1, Q6
mod preferences;
mod profiles;
mod reactions; mod rules_schema; mod likes_migration; // R1; if-then posts; U-60: likes per profile
mod review;
mod review_migration;
mod review_schema;
mod schema;
mod setting_key;
mod settings;
mod theme_settings;
mod thinking;
mod thinking_schema;
mod trending; mod trash; mod network_moves; mod network_bundle; mod network_purge; // U-09: the Trash; Manage networks
pub(super) mod versions;

#[cfg(test)]
mod tests;

pub use catalogue::{build_catalogue_search, fts_match_expression, CatalogueSearch, DocumentText};
pub use arena::ArenaRecord;
pub use journal::StoredRecord; pub use journey::JourneyRows;
pub use posts_fts::{post_match_expression, query_match_expression, search_terms, word_terms};
pub use restore::{verify_database_file, DatabaseSummary};
pub use preferences::{preference_rows, PREFERENCE_KEYS};
pub use setting_key::SettingKey; pub use network_moves::MoveSpec; pub use network_bundle::BundleSpec;

use crate::error::{AppError, Result};
use jiff::Timestamp;
use rusqlite::Connection;
use std::path::{Path, PathBuf};

/// Database file name, both in the per-user data folder and as the legacy `./` file.
pub const DEFAULT_DB_FILE: &str = "simulacra.db";

/// `author_json` value of a post whose author is a live profile (no archived snapshot).
const EMPTY_AUTHOR_SNAPSHOT: &str = "{}";

/// SQLite integer encoding of a `true` boolean flag.
const SQL_TRUE: i64 = 1;
/// SQLite integer encoding of a `false` boolean flag.
const SQL_FALSE: i64 = 0;

/// Primary SQLite persistence manager.
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Opens or creates a database at the specified path and runs migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let conn = Connection::open(path.as_ref()).map_err(db_err)?;
        conn.execute_batch(schema::PERFORMANCE_PRAGMAS).map_err(db_err)?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    /// Opens an in-memory SQLite database (primarily for testing).
    pub fn in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory().map_err(db_err)?;

        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    /// File path of the open database (empty for an in-memory database).
    pub fn path(&self) -> String {
        self.conn.path().unwrap_or_default().to_string()
    }

    /// Database path in the per-user application-data folder (or `SIMULACRA_DB_PATH`),
    /// without touching the file system.
    pub fn default_path() -> PathBuf {
        location::resolve_db_path(&env_var, location::Platform::current(), DEFAULT_DB_FILE)
    }

    /// [`Self::default_path`], after creating its folder and copying a legacy
    /// `./simulacra.db` there once.
    pub fn prepare_default_path() -> PathBuf {
        location::prepare_db_path(&env_var, location::Platform::current(), Path::new(DEFAULT_DB_FILE))
    }
}

/// Reads a process environment variable.
fn env_var(key: &str) -> Option<String> {
    std::env::var(key).ok()
}

/// Maps any displayable storage error into the application's database error variant.
fn db_err(e: impl ToString) -> AppError {
    AppError::DatabaseError(e.to_string())
}

/// Encodes a boolean flag as a SQLite integer.
fn sql_bool(flag: bool) -> i64 {
    if flag {
        SQL_TRUE
    } else {
        SQL_FALSE
    }
}

/// Parses an RFC 3339 timestamp column, falling back to the current time when malformed.
fn parse_timestamp(raw: &str) -> Timestamp {
    crate::time::parse_timestamp(raw).unwrap_or_else(Timestamp::now)
}

/// Collects mapped rows, converting the first row error into an application error.
fn collect_rows<T>(rows: impl Iterator<Item = rusqlite::Result<T>>) -> Result<Vec<T>> {
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(db_err)?);
    }
    Ok(out)
}
