//! U-02: saved drafts live in the vault, survive a restart, and go when cleared.

use crate::domain::data::export::SETTINGS_ALLOW_LIST;
use crate::domain::drafts::DraftPlace;
use crate::domain::PostId;
use crate::state::store::AppState;
use crate::storage::{Database, SettingKey, Vault};
use serde_json::json;

fn at(second: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_second(1_800_000_000 + second).expect("a time")
}

fn temp_db_path() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("simulacra-drafts-{}.db", uuid::Uuid::new_v4()))
}

#[test]
fn a_draft_is_saved_replaced_and_cleared() {
    let state = AppState::new_in_memory();
    assert!(state.saved_drafts().is_empty());
    state.save_draft(DraftPlace::Thread, json!({"texts": ["one"]}), at(1));
    state.save_draft(DraftPlace::Thread, json!({"texts": ["one", "two"]}), at(2));
    let kept = state.saved_draft(&DraftPlace::Thread).expect("kept");
    assert_eq!((kept.body, kept.saved_at), (json!({"texts": ["one", "two"]}), at(2)));
    state.clear_draft(&DraftPlace::Thread);
    assert!(state.saved_draft(&DraftPlace::Thread).is_none());
}

#[test]
fn drafts_of_different_places_stand_apart() {
    let state = AppState::new_in_memory();
    let (first, second) = (DraftPlace::Reply(PostId::new("a")), DraftPlace::Reply(PostId::new("b")));
    state.save_draft(first.clone(), json!("to a"), at(1));
    state.save_draft(second.clone(), json!("to b"), at(2));
    state.save_draft(DraftPlace::Journal, json!({"body": "today"}), at(3));
    state.clear_draft(&first);
    assert!(state.saved_draft(&first).is_none());
    assert_eq!(state.saved_draft(&second).map(|draft| draft.body), Some(json!("to b")));
    assert_eq!(state.saved_drafts().len(), 2);
}

#[test]
fn drafts_survive_a_reload_of_the_vault() {
    let vault = Vault::spawn(Database::in_memory().expect("db")).expect("vault");
    let state = AppState::fallback_seed(Some(vault.clone()));
    state.save_draft(DraftPlace::Quick, json!("half a thought"), at(4));
    let loaded = AppState::load_from_db(&vault).expect("reload");
    assert_eq!(loaded.saved_draft(&DraftPlace::Quick).map(|draft| draft.body), Some(json!("half a thought")));
}

#[test]
fn drafts_survive_a_restart_and_a_cleared_one_stays_gone() {
    let path = temp_db_path();
    let state = AppState::with_db_path(&path);
    assert!(state.load_error.is_none());
    state.save_draft(DraftPlace::Edit(PostId::new("p")), json!({"texts": ["edited"]}), at(1));
    state.save_draft(DraftPlace::Journal, json!({"body": "dear diary"}), at(2));
    drop(state); // the vault worker flushes every queued write on its way out
    let restarted = AppState::with_db_path(&path);
    assert_eq!(restarted.saved_drafts().len(), 2, "both drafts came back");
    restarted.clear_draft(&DraftPlace::Journal);
    drop(restarted);
    let again = AppState::with_db_path(&path);
    assert!(again.saved_draft(&DraftPlace::Journal).is_none(), "a cleared draft stays cleared");
    assert!(again.saved_draft(&DraftPlace::Edit(PostId::new("p"))).is_some());
    drop(again);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn drafts_never_leave_in_an_export_and_need_no_vault() {
    assert!(!SETTINGS_ALLOW_LIST.contains(&SettingKey::SavedDrafts), "unsent writing is not exported");
    let state = AppState::fallback_seed(None);
    state.save_draft(DraftPlace::Thread, json!("nowhere to keep it"), at(1));
    assert!(state.saved_drafts().is_empty(), "without a vault nothing is kept, and nothing fails");
}
