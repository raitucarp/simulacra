//! Tree frames in the store: children name their parent and survive a reload, taking a
//! parent off the board lifts its children up, and a mode is kept per frame.

use crate::domain::frames::tree::{under, TreePiece};
use crate::domain::frames::{mode_of, Place, ToolKey};
use crate::domain::PostId;
use crate::state::store::AppState;
use crate::storage::{Database, Vault};

const TOP: Place = Place::Branch { parent: None };

#[test]
fn children_name_their_parent_and_keep_it_through_a_reload() {
    let vault = Vault::spawn(Database::in_memory().expect("in-memory db")).expect("vault");
    let mut state = AppState::fallback_seed(Some(vault.clone()));
    let frame = state.start_frame(ToolKey::IssueTree, "Why are sales down?", None).expect("started");
    let branch = state.add_piece(&frame, TOP, "Fewer visitors").expect("branch");
    let child = state.add_piece(&frame, under(branch.clone()), "Search traffic fell").expect("child");
    let reloaded = AppState::load_from_db(&vault).expect("reload");
    let pieces = reloaded.frame_pieces(&frame);
    let found = pieces.iter().find(|piece| piece.id == child).expect("the child");
    assert_eq!(found.tree_place(), &under(branch.clone()));
    let (of, place) = reloaded.frame_of_piece(reloaded.get_post(&child).unwrap()).expect("a piece");
    assert_eq!((of, place), (frame, under(branch)));
}

#[test]
fn taking_a_parent_off_lifts_its_children_to_its_place() {
    let mut state = AppState::new_in_memory();
    let frame = state.start_frame(ToolKey::Ishikawa, "Why are orders late?", None).expect("started");
    let cause = state.add_piece(&frame, Place::Lane(1), "No checklist for packing").expect("cause");
    let deeper = state.add_piece(&frame, under(cause.clone()), "Nobody owns the process").expect("sub-cause");
    let deepest = state.add_piece(&frame, under(deeper.clone()), "Roles were never written down").expect("sub-sub-cause");
    state.remove_piece(&frame, &deeper).expect("removed");
    let place = |state: &AppState, id: &PostId| state.frame_pieces(&frame).into_iter().find(|piece| &piece.id == id).map(|piece| piece.place);
    assert_eq!(place(&state, &deeper), None);
    assert_eq!(place(&state, &deepest), Some(under(cause.clone())), "lifted under the removed piece's parent");
    state.remove_piece(&frame, &cause).expect("removed");
    assert_eq!(state.frame_pieces(&frame).into_iter().map(|piece| piece.place).collect::<Vec<_>>(), vec![Place::Lane(1)]);
}

#[test]
fn a_frame_keeps_the_mode_it_shows() {
    let mut state = AppState::new_in_memory();
    let frame = state.start_frame(ToolKey::FirstPrinciples, "Why do builds fail?", None).expect("started");
    assert_eq!(state.frame(&frame).and_then(|(_, spec)| mode_of(spec)), Some("principles"));
    state.set_frame_mode(&frame, "five_whys").expect("set");
    assert_eq!(state.frame(&frame).and_then(|(_, spec)| mode_of(spec)), Some("five_whys"));
    state.set_frame_mode(&frame, "spiral").expect("set");
    assert_eq!(state.frame(&frame).and_then(|(_, spec)| mode_of(spec)), Some("principles"), "an unknown mode reads as the default");
}
