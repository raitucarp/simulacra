//! Frames in the store: starting, writing, linking, moving and removing pieces, pieces kept off
//! the timeline, to-dos from pieces, and all of it surviving a reload from the vault.

use crate::domain::frames::{Place, Quadrant, ToolKey};
use crate::state::store::AppState;
use crate::storage::{Database, Vault};

fn with_vault() -> (AppState, Vault) {
    let vault = Vault::spawn(Database::in_memory().expect("in-memory db")).expect("vault");
    (AppState::fallback_seed(Some(vault.clone())), vault)
}

const DO: Place = Place::Quadrant(Quadrant::TopLeft);
const DROP: Place = Place::Quadrant(Quadrant::BottomRight);

#[test]
fn a_frame_keeps_its_pieces_and_their_places_through_a_reload() {
    let (mut state, vault) = with_vault();
    let about = state.submit_post("Too much on my plate this week").expect("posted");
    let frame = state.start_frame(ToolKey::Eisenhower, "What do I do first this week?", Some(about.clone())).expect("started");
    let piece = state.add_piece(&frame, DO, "Pay the electricity bill").expect("piece");
    let old = state.submit_post("Reply to the landlord").expect("posted");
    state.link_piece(&frame, &old, DROP).expect("linked");
    state.move_piece(&frame, &piece, Place::Quadrant(Quadrant::TopRight)).expect("moved");
    let reloaded = AppState::load_from_db(&vault).expect("reload");
    let (post, spec) = reloaded.frame(&frame).expect("a frame");
    assert_eq!((spec.tool, spec.about.as_ref(), post.quote_id.as_ref()), (ToolKey::Eisenhower, Some(&about), Some(&about)));
    let pieces: Vec<_> = reloaded.frame_pieces(&frame).into_iter().map(|p| (p.id, p.place, p.linked)).collect();
    assert_eq!(pieces, vec![(piece.clone(), Place::Quadrant(Quadrant::TopRight), false), (old.clone(), DROP, true)]);
    assert_eq!(reloaded.get_post(&old).and_then(|p| p.extras.slot.clone()), None, "a linked post is not changed");
    let (found, place) = reloaded.frame_of_piece(reloaded.get_post(&old).unwrap()).expect("linked piece");
    assert_eq!((found, place), (frame.clone(), DROP));
}

#[test]
fn pieces_stay_off_the_timeline_under_their_frame() {
    let mut state = AppState::new_in_memory();
    let frame = state.start_frame(ToolKey::Eisenhower, "This week?", None).expect("started");
    let piece = state.add_piece(&frame, DO, "Call mum").expect("piece");
    let feed: Vec<_> = state.feed_posts().map(|post| post.id.clone()).collect();
    assert!(feed.contains(&frame) && !feed.contains(&piece));
    assert_eq!(state.frames().next().map(|post| post.id.clone()), Some(frame.clone()));
    state.remove_piece(&frame, &piece).expect("removed");
    assert!(state.frame_pieces(&frame).is_empty());
    assert!(state.feed_posts().any(|post| post.id == piece), "a removed piece is a plain reply again");
}

#[test]
fn removing_a_link_leaves_the_post_and_bad_moves_fail() {
    let mut state = AppState::new_in_memory();
    let frame = state.start_frame(ToolKey::Eisenhower, "This week?", None).expect("started");
    let other = state.submit_post("Water the plants").expect("posted");
    assert!(state.move_piece(&frame, &other, DO).is_err(), "not a piece yet");
    assert!(state.link_piece(&frame, &frame, DO).is_err(), "a frame is not its own piece");
    state.link_piece(&frame, &other, DO).expect("linked");
    state.link_piece(&frame, &other, DROP).expect("linking again moves it");
    assert_eq!(state.frame_pieces(&frame).len(), 1);
    state.remove_piece(&frame, &other).expect("unlinked");
    assert!(state.frame_pieces(&frame).is_empty() && state.get_post(&other).is_some());
}

#[test]
fn a_do_piece_becomes_a_to_do_due_today_and_a_drop_piece_does_not() {
    let mut state = AppState::new_in_memory();
    let frame = state.start_frame(ToolKey::Eisenhower, "This week?", None).expect("started");
    let doing = state.add_piece(&frame, DO, "Renew the passport").expect("piece");
    let dropping = state.add_piece(&frame, DROP, "Sort old emails").expect("piece");
    let todo = state.piece_to_todo(&frame, &doing).expect("a to-do");
    let todo = state.get_post(&todo).expect("posted");
    assert_eq!(todo.content, "[ ] Renew the passport ^today");
    assert_eq!(todo.quote_id.as_ref(), Some(&doing));
    assert!(state.piece_to_todo(&frame, &dropping).is_err());
}

#[test]
fn a_locked_post_is_never_framed() {
    let mut state = AppState::new_in_memory();
    let locked = crate::state::store::tests::locked::locked_post(&mut state);
    assert!(state.start_frame(ToolKey::Eisenhower, "About this?", Some(locked)).is_err());
}
