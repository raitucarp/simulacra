//! The Journey tables (WS4), created by the v11 migration and read by the Journey alone.
//! Events hold ids, times and amounts only, never any text of a post or an entry:
//! - `journey_events`: what happened, append-only, one row per (kind, source);
//! - `journey_badges`: the badges and trophies earned;
//! - `journey_quests`: the quest nodes reached;
//! - `journey_profile`: one JSON row (backfill, reset, celebrations);
//! - `pomodoro_cycles`: completed work periods, one tree each, with what they worked on (a
//!   post's id, or a to-do or goal by its name).

use super::{db_err, Database};
use crate::error::Result;

/// v11: the Journey tables exist.
pub(super) const JOURNEY_VERSION: i64 = 11;

const CREATE_JOURNEY: &str = r#"
    CREATE TABLE IF NOT EXISTS journey_events (
        kind TEXT NOT NULL,
        source_id TEXT NOT NULL,
        at TEXT NOT NULL,
        day TEXT NOT NULL,
        amount INTEGER NOT NULL DEFAULT 1,
        PRIMARY KEY (kind, source_id)
    );
    CREATE INDEX IF NOT EXISTS idx_journey_events_at ON journey_events(at);

    CREATE TABLE IF NOT EXISTS journey_badges (
        id TEXT PRIMARY KEY,
        earned_at TEXT NOT NULL
    );

    CREATE TABLE IF NOT EXISTS journey_quests (
        line TEXT NOT NULL,
        node TEXT NOT NULL,
        record_json TEXT NOT NULL,
        PRIMARY KEY (line, node)
    );

    CREATE TABLE IF NOT EXISTS journey_profile (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        profile_json TEXT NOT NULL
    );

    CREATE TABLE IF NOT EXISTS pomodoro_cycles (
        id TEXT PRIMARY KEY,
        day TEXT NOT NULL,
        ended_at TEXT NOT NULL,
        record_json TEXT NOT NULL
    );
    CREATE INDEX IF NOT EXISTS idx_pomodoro_cycles_day ON pomodoro_cycles(day);
"#;

impl Database {
    /// v10 → v11: creates the Journey tables.
    pub(super) fn migrate_journey_tables(&self) -> Result<()> {
        self.conn.execute_batch(CREATE_JOURNEY).map_err(db_err)
    }
}
