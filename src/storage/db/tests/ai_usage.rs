//! What was spent on AI (P12): the v13 usage table, adding to a day's row, reloading it from
//! disk, and an older vault carrying the budget's counted day over.

use crate::domain::spend::{UsageLedger, UsageSource, UsageTotal};
use crate::domain::ProfileId;
use crate::storage::db::versions::LATEST_VERSION;
use crate::storage::db::Database;
use crate::storage::SettingKey;

fn ada() -> UsageSource {
    UsageSource::Agent(ProfileId::new("ada"))
}

#[test]
fn spend_adds_up_per_day_and_source_and_survives_a_reload() {
    let path = std::env::temp_dir().join(format!("simulacra-usage-{}.db", uuid::Uuid::new_v4()));
    let db = Database::open(&path).expect("db");
    db.add_ai_usage("2026-12-11", &ada(), 1, 400).expect("add");
    db.add_ai_usage("2026-12-11", &ada(), 2, 600).expect("add");
    db.add_ai_usage("2026-12-11", &UsageSource::Tools, 1, 50).expect("add");
    db.add_ai_usage("2026-11-02", &UsageSource::Search, 3, 90).expect("add");
    drop(db);
    let reopened = Database::open(&path).expect("reopen");
    let ledger = UsageLedger::from_rows(reopened.load_ai_usage("2026-12-01").expect("load"));
    assert_eq!(ledger.rows().len(), 2, "rows before the first day asked for are left out");
    assert_eq!(ledger.on("2026-12-11"), UsageTotal { requests: 4, tokens: 1_050 });
    assert_eq!(ledger.by_source("2026-12-11")[0].month, UsageTotal { requests: 3, tokens: 1_000 });
    drop(reopened);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn an_older_vault_gains_the_table_with_the_day_its_budget_counted() {
    let db = Database::in_memory().expect("db");
    db.conn.execute_batch("DROP TABLE ai_usage; PRAGMA user_version = 12;").expect("an old vault");
    db.set_setting(SettingKey::EmbeddingUsage, r#"{"day":"2026-12-10","requests":7,"tokens":2100}"#).expect("budget");
    db.init_schema().expect("migrates");
    assert_eq!(db.schema_version().expect("version"), LATEST_VERSION);
    let rows = db.load_ai_usage("2026-01-01").expect("load");
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].day.as_str(), &rows[0].source, rows[0].total), ("2026-12-10", &UsageSource::Earlier, UsageTotal { requests: 7, tokens: 2_100 }));
}

#[test]
fn an_older_vault_without_a_counted_day_starts_empty() {
    let db = Database::in_memory().expect("db");
    db.conn.execute_batch("DROP TABLE ai_usage; PRAGMA user_version = 12;").expect("an old vault");
    db.init_schema().expect("migrates");
    assert!(db.load_ai_usage("2000-01-01").expect("load").is_empty());
}
