//! What was spent on AI (P12), created by the v13 migration: `ai_usage` keeps one row per
//! local day and source (an agent, the tools, the search index) with its requests and
//! estimated tokens. The migration carries over the day the daily budget had counted before,
//! as one "earlier" row, so today's total still matches the budget after the update.

use super::{collect_rows, db_err, Database};
use crate::domain::spend::{UsageRow, UsageSource, UsageTotal};
use crate::error::Result;
use rusqlite::params;

/// v13: the AI usage table exists, seeded with the day the budget had counted.
pub(super) const AI_USAGE_VERSION: i64 = 13;

const CREATE_AI_USAGE: &str = r#"
    CREATE TABLE IF NOT EXISTS ai_usage (
        day TEXT NOT NULL,
        source TEXT NOT NULL,
        requests INTEGER NOT NULL,
        tokens INTEGER NOT NULL,
        PRIMARY KEY (day, source)
    );
    INSERT OR IGNORE INTO ai_usage (day, source, requests, tokens)
        SELECT json_extract(value, '$.day'), 'earlier', coalesce(json_extract(value, '$.requests'), 0), coalesce(json_extract(value, '$.tokens'), 0)
        FROM settings WHERE key = 'embeddings.usage' AND json_valid(value) AND coalesce(json_extract(value, '$.day'), '') <> '';
"#;

const ADD_USAGE: &str = "INSERT INTO ai_usage (day, source, requests, tokens) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(day, source) DO UPDATE SET requests = requests + excluded.requests, tokens = tokens + excluded.tokens";
const SELECT_SINCE: &str = "SELECT day, source, requests, tokens FROM ai_usage WHERE day >= ?1 ORDER BY day, source";

impl Database {
    /// v12 → v13: creates the usage table and carries over the budget's day.
    pub(super) fn migrate_ai_usage(&self) -> Result<()> {
        self.conn.execute_batch(CREATE_AI_USAGE).map_err(db_err)
    }

    /// Adds `requests` and `tokens` to `source`'s spend on `day`.
    pub fn add_ai_usage(&self, day: &str, source: &UsageSource, requests: u32, tokens: u32) -> Result<()> {
        self.conn.execute(ADD_USAGE, params![day, source.key(), requests, tokens]).map_err(db_err).map(|_| ())
    }

    /// Every row from `first_day` on, oldest first.
    pub fn load_ai_usage(&self, first_day: &str) -> Result<Vec<UsageRow>> {
        let mut stmt = self.conn.prepare(SELECT_SINCE).map_err(db_err)?;
        let rows = stmt.query_map([first_day], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, u32>(2)?, row.get::<_, u32>(3)?))).map_err(db_err)?;
        let rows = collect_rows(rows)?.into_iter().map(|(day, source, requests, tokens)| UsageRow { day, source: UsageSource::from_key(&source), total: UsageTotal { requests, tokens } });
        Ok(rows.collect())
    }
}
