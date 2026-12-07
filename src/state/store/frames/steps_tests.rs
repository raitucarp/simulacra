//! Step frames in the store: an SBI frame drafts its feedback from its steps, in order, as a
//! reply to the post it is about; other pieces draft nothing.

use crate::domain::frames::{Place, ToolKey};
use crate::state::store::AppState;

#[test]
fn an_sbi_frame_drafts_its_feedback_in_step_order_to_the_post_it_is_about() {
    let mut state = AppState::fallback_seed(None);
    let about = state.submit_post("Monday's review went badly").expect("posted");
    let frame = state.start_frame(ToolKey::Sbi, "How do I tell Ana?", Some(about.clone())).expect("started");
    let impact = state.add_piece(&frame, Place::Step(2), "I lost my train of thought.").expect("impact");
    state.add_piece(&frame, Place::Step(0), "In Monday's review,").expect("situation");
    state.add_piece(&frame, Place::Step(1), "you interrupted me twice.").expect("behaviour");
    let (target, text) = state.piece_draft(&frame, &impact).expect("a draft");
    assert_eq!(target, about);
    assert_eq!(text, "In Monday's review,\n\nyou interrupted me twice.\n\nI lost my train of thought.");
    assert_eq!(state.frame_piece_texts(&frame).len(), 3);
}

#[test]
fn a_frame_about_nothing_drafts_to_itself_and_other_tools_draft_nothing() {
    let mut state = AppState::fallback_seed(None);
    let frame = state.start_frame(ToolKey::Sbi, "Feedback for the team", None).expect("started");
    let piece = state.add_piece(&frame, Place::Step(0), "At standup today,").expect("piece");
    assert_eq!(state.piece_draft(&frame, &piece).map(|(target, _)| target).ok(), Some(frame));
    let ooda = state.start_frame(ToolKey::OodaLoop, "Launch now?", None).expect("started");
    let act = state.add_piece(&ooda, Place::Step(3), "Ship the beta").expect("piece");
    assert!(state.piece_draft(&ooda, &act).is_err());
    let todo = state.piece_to_todo(&ooda, &act).expect("act becomes a to-do");
    assert!(state.get_post(&todo).is_some_and(|post| post.content.starts_with("[ ] Ship the beta ^today")));
}
