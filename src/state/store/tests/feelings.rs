//! Feeling posts (M1): stored with their emojis, intensity and note, and read back so.

use crate::domain::post::{Intensity, PostKind};
use crate::error::AppError;
use crate::state::store::{AppState, ThreadAnchor};
use crate::storage::{Database, Vault};

pub(super) fn tender() -> PostKind {
    PostKind::feeling(&["🥹".to_string(), "💛".to_string()], Intensity::new(4), "a letter from home").expect("valid")
}

#[test]
fn a_feeling_is_posted_with_its_text_and_kind() {
    let mut state = AppState::new_in_memory();
    let id = state.submit_feeling(tender(), &ThreadAnchor::default()).expect("posted");
    let post = state.get_post(&id).expect("on the timeline");
    assert_eq!(post.kind, tender());
    assert_eq!(post.content, "🥹💛 a letter from home");
    assert_eq!(state.submit_feeling(PostKind::Question, &ThreadAnchor::default()), Err(AppError::EmptyContent), "only feelings");
}

#[test]
fn a_feeling_survives_a_restart() {
    let vault = Vault::spawn(Database::in_memory().expect("db")).expect("vault");
    let mut state = AppState::fallback_seed(Some(vault.clone()));
    let id = state.submit_feeling(tender(), &ThreadAnchor::default()).expect("posted");
    let loaded = AppState::load_from_db(&vault).expect("reload");
    assert_eq!(loaded.get_post(&id).expect("stored").kind, tender());
}

#[test]
fn a_scheduled_feeling_waits_outside_the_timeline() {
    let mut state = AppState::new_in_memory();
    let now = jiff::Timestamp::now();
    let later = now + jiff::SignedDuration::from_hours(1);
    let id = state.post_feeling(tender(), &ThreadAnchor::default(), Some(later), now).expect("scheduled");
    assert!(state.get_post(&id).is_none(), "U-05: not out yet");
    assert_eq!(state.scheduled_post(&id).expect("waiting").kind, tender());
    assert_eq!(state.post_feeling(tender(), &ThreadAnchor::default(), Some(now), now), Err(AppError::ScheduleNotInFuture));
}

#[test]
fn undo_after_posting_takes_back_the_thread_and_the_waiting_posts() {
    let mut state = AppState::new_in_memory();
    let (before, now) = (state.posts.len(), jiff::Timestamp::now());
    let thread = [crate::state::store::ThreadDraft::text("first"), crate::state::store::ThreadDraft::text("second")];
    let posted = state.submit_thread(&thread, &ThreadAnchor::default()).expect("posted");
    let waiting = state.schedule_thread(&thread, &ThreadAnchor::default(), now + jiff::SignedDuration::from_hours(1), now).expect("scheduled");
    assert!(state.can_withdraw(&posted) && state.can_withdraw(&waiting));
    state.withdraw_posts(&posted).expect("withdrawn");
    state.withdraw_posts(&waiting).expect("cancelled");
    assert_eq!(state.posts.len(), before);
    assert!(state.scheduled_posts().is_empty());
    assert!(!state.can_withdraw(&posted), "already gone");
}
