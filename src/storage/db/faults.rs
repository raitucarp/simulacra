//! Forced write failures (U-11), for tests and debug builds only: temporary triggers make every
//! write to the named tables fail the way a full disk would, while every read still works. A
//! debug build reads the tables from [`FAIL_WRITES_ENV`] (`posts,documents`) when it opens its
//! vault at startup (not other databases, like a fixture being built), so a failed save can be
//! shown and pictured.

use super::{db_err, Database};
use crate::error::Result;

/// Comma-separated tables whose writes fail in a debug build.
pub const FAIL_WRITES_ENV: &str = "SIMULACRA_FAIL_WRITES";
/// What a forced failure says (as SQLite's own message for a full disk).
const FORCED_MESSAGE: &str = "database or disk is full";
const WRITES: [&str; 3] = ["INSERT", "UPDATE", "DELETE"];

/// Whether `table` is a plain name (it is spliced into the trigger's SQL).
fn plain(table: &str) -> bool {
    !table.is_empty() && table.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

impl Database {
    /// Makes every later insert, update and delete on `table` fail on this connection.
    pub fn fail_writes_to(&self, table: &str) -> Result<()> {
        if !plain(table) {
            return Err(db_err(format!("not a table name: {table}")));
        }
        let triggers: String = WRITES
            .iter()
            .map(|write| format!("CREATE TEMP TRIGGER IF NOT EXISTS fail_{table}_{write} BEFORE {write} ON {table} BEGIN SELECT RAISE(ABORT, '{FORCED_MESSAGE}'); END;"))
            .collect();
        self.conn.execute_batch(&triggers).map_err(db_err)
    }

    /// Forces the failures [`FAIL_WRITES_ENV`] names (debug builds only).
    pub fn fail_writes_from_env(&self) {
        if !cfg!(debug_assertions) {
            return;
        }
        let tables = std::env::var(FAIL_WRITES_ENV).unwrap_or_default();
        for table in tables.split(',').map(str::trim).filter(|table| !table.is_empty()) {
            if let Err(err) = self.fail_writes_to(table) {
                eprintln!("simulacra: {FAIL_WRITES_ENV}: {err}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::storage::Database;

    #[test]
    fn a_forced_failure_stops_writes_but_not_reads() {
        let db = Database::in_memory().unwrap();
        db.set_setting(crate::storage::SettingKey::SchedulerEnabled, "1").unwrap();
        db.fail_writes_to("settings").unwrap();
        assert!(db.set_setting(crate::storage::SettingKey::SchedulerEnabled, "0").is_err());
        assert_eq!(db.get_setting(crate::storage::SettingKey::SchedulerEnabled).unwrap().as_deref(), Some("1"));
        assert!(db.fail_writes_to("posts; DROP TABLE posts").is_err());
    }
}
