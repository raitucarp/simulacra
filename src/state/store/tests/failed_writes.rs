//! U-11: a write the vault fails is reported on the failure channel, and reloading the store
//! from the vault takes back every change that was not stored, and keeps every one that was.

use crate::state::store::AppState;

/// A store whose vault fails every write to `table` from now on, with its failure receiver.
fn failing(table: &'static str) -> (AppState, tokio::sync::mpsc::UnboundedReceiver<crate::error::AppError>) {
    let state = AppState::new_in_memory();
    let vault = state.db.clone().expect("in-memory vault");
    let failures = vault.take_failures().expect("first take");
    vault.flush().unwrap();
    vault.write(move |db| db.fail_writes_to(table)).unwrap();
    (state, failures)
}

/// Waits for the queued writes, then rolls back if one failed (as the shell does).
fn settle(state: &mut AppState, failures: &mut tokio::sync::mpsc::UnboundedReceiver<crate::error::AppError>) -> bool {
    state.db.as_ref().unwrap().flush().unwrap();
    let mut failed = false;
    while failures.try_recv().is_ok() {
        failed = true;
    }
    if failed {
        state.reload_from_vault().expect("reload");
    }
    failed
}

#[test]
fn a_like_that_was_not_stored_is_taken_back() {
    let (mut state, mut failures) = failing("posts");
    let post = state.posts.iter().find(|post| !post.is_liked).expect("an unliked post").id.clone();
    let likes = state.get_post(&post).unwrap().likes;
    state.toggle_like(&post);
    assert!(state.get_post(&post).unwrap().is_liked, "the like shows at once");
    assert!(settle(&mut state, &mut failures), "the failed write is reported");
    let reloaded = state.get_post(&post).unwrap();
    assert!(!reloaded.is_liked && reloaded.likes == likes, "the like was never stored, so it is gone");
}

#[test]
fn a_post_that_was_not_stored_disappears_and_a_deleted_one_comes_back() {
    let (mut state, mut failures) = failing("posts");
    let count = state.posts.len();
    let kept = state.posts.iter().find(|post| !state.is_immutable(post)).expect("a deletable post").id.clone();
    let new = state.submit_post("Never reaches the disk").expect("in memory");
    assert!(settle(&mut state, &mut failures));
    assert!(state.get_post(&new).is_none() && state.posts.len() == count);
    state.delete_post(&kept).expect("in memory");
    assert!(settle(&mut state, &mut failures));
    assert!(state.get_post(&kept).is_some(), "the delete failed, so the post is still there");
    assert_eq!(state.index.position(kept.as_str()).map(|at| &state.posts[at].id), Some(&kept), "the index follows the reload");
}

#[test]
fn stored_changes_survive_the_rollback_of_another() {
    let (mut state, mut failures) = failing("documents");
    let liked = state.posts.iter().find(|post| !post.is_liked).unwrap().id.clone();
    state.toggle_like(&liked);
    let doc = state.documents[0].id.clone();
    state.delete_document(&doc).expect("in memory");
    assert!(settle(&mut state, &mut failures));
    assert!(state.documents.iter().any(|d| d.id == doc), "the failed delete is taken back");
    assert!(state.get_post(&liked).unwrap().is_liked, "the stored like stays");
}

#[test]
fn the_session_is_kept_through_a_rollback() {
    let (mut state, mut failures) = failing("posts");
    state.active_tab = crate::state::NavigationTab::Knowledge;
    let engagement = state.engagement;
    state.submit_post("lost").unwrap();
    state.draft_text = "half a thought".into(); // typed while the save was on its way
    assert!(settle(&mut state, &mut failures));
    assert_eq!(state.active_tab, crate::state::NavigationTab::Knowledge);
    assert_eq!(state.draft_text, "half a thought");
    assert!(state.engagement > engagement, "views keyed on engagement refresh");
}

#[test]
fn a_store_without_a_vault_has_nothing_to_reload() {
    let mut state = AppState::new_in_memory();
    state.db = None;
    let count = state.posts.len();
    state.reload_from_vault().unwrap();
    assert_eq!(state.posts.len(), count);
}
