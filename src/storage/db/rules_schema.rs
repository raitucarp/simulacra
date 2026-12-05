//! What rules did (if-then posts), created by the v12 migration. The rules themselves are
//! posts of the `rule` kind; `rule_runs` keeps one row per run: which rule, for which post,
//! when, and the whole record (what it did, what it skipped, how to take it back).

use super::{collect_rows, db_err, parse_timestamp, Database};
use crate::domain::rules::RuleRun;
use crate::domain::PostId;
use crate::error::Result;
use crate::time::rfc3339;
use rusqlite::params;

/// v12: the rule runs table exists.
pub(super) const RULES_VERSION: i64 = 12;

const CREATE_RULES: &str = r#"
    CREATE TABLE IF NOT EXISTS rule_runs (
        id TEXT PRIMARY KEY,
        rule_id TEXT NOT NULL,
        post_id TEXT,
        at TEXT NOT NULL,
        record_json TEXT NOT NULL
    );
    CREATE INDEX IF NOT EXISTS idx_rule_runs_rule ON rule_runs(rule_id, at);
"#;

const UPSERT_RUN: &str = "INSERT INTO rule_runs (id, rule_id, post_id, at, record_json) VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT(id) DO UPDATE SET record_json = excluded.record_json";
const SELECT_RUNS: &str = "SELECT record_json, at FROM rule_runs ORDER BY at";
const DELETE_RUNS_OF: &str = "DELETE FROM rule_runs WHERE rule_id = ?1";

impl Database {
    /// v11 → v12: creates the rule runs table.
    pub(super) fn migrate_rules_tables(&self) -> Result<()> {
        self.conn.execute_batch(CREATE_RULES).map_err(db_err)
    }

    /// Inserts `run`, or replaces its record (after an undo).
    pub fn save_rule_run(&self, run: &RuleRun) -> Result<()> {
        let json = serde_json::to_string(run).map_err(db_err)?;
        let post = run.post.as_ref().map(PostId::as_str);
        self.conn.execute(UPSERT_RUN, params![run.id, run.rule.as_str(), post, rfc3339(run.at), json]).map_err(db_err).map(|_| ())
    }

    /// Every run, oldest first; a record a newer version wrote that cannot be read is skipped.
    pub fn load_rule_runs(&self) -> Result<Vec<RuleRun>> {
        let mut stmt = self.conn.prepare(SELECT_RUNS).map_err(db_err)?;
        let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))).map_err(db_err)?;
        let runs = collect_rows(rows)?.into_iter().filter_map(|(json, at)| serde_json::from_str::<RuleRun>(&json).ok().map(|run| RuleRun { at: parse_timestamp(&at), ..run })).collect();
        Ok(runs)
    }

    /// Forgets the runs of the deleted rule `rule`.
    pub fn delete_rule_runs(&self, rule: &PostId) -> Result<()> {
        self.conn.execute(DELETE_RUNS_OF, params![rule.as_str()]).map_err(db_err).map(|_| ())
    }
}
