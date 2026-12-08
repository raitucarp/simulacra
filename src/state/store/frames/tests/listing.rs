//! The Frames screen's list: none without frames, then every frame with its tool, question and
//! pieces, the one changed last first (a new piece moves an older frame up).

use crate::domain::frames::{Place, Quadrant, ToolKey};
use crate::domain::PostId;
use crate::state::store::AppState;
use jiff::Timestamp;

fn dated(state: &mut AppState, id: &PostId, at: Timestamp) {
    state.posts.iter_mut().find(|post| &post.id == id).expect("a post").created_at = at;
}

#[test]
fn no_frame_lists_nothing() {
    let state = AppState::new_in_memory();
    assert!(state.frame_listings().is_empty());
}

#[test]
fn frames_list_newest_change_first_with_their_pieces() {
    let mut state = AppState::new_in_memory();
    let older = state.start_frame(ToolKey::Eisenhower, "What first this week?", None).expect("started");
    let newer = state.start_frame(ToolKey::SixHats, "Move to the coast?", None).expect("started");
    dated(&mut state, &older, crate::time::utc(2026, 11, 1, 9, 0, 0));
    dated(&mut state, &newer, crate::time::utc(2026, 11, 2, 9, 0, 0));
    let order: Vec<PostId> = state.frame_listings().into_iter().map(|row| row.id).collect();
    assert_eq!(order, vec![newer.clone(), older.clone()]);

    let piece = state.add_piece(&older, Place::Quadrant(Quadrant::TopLeft), "Pay the bill").expect("piece");
    dated(&mut state, &piece, crate::time::utc(2026, 11, 3, 9, 0, 0));
    let rows = state.frame_listings();
    let first = rows.first().expect("a row");
    assert_eq!((&first.id, first.tool, first.question.as_str(), first.pieces), (&older, ToolKey::Eisenhower, "What first this week?", 1));
    assert_eq!(first.changed, crate::time::utc(2026, 11, 3, 9, 0, 0), "a new piece is a change");
    assert_eq!(rows.len(), 2);
}
