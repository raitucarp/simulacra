//! Table boards in the store: weights, scores and picks survive a reload, and a Zwicky
//! combination is published as a post quoting its frame.

use crate::domain::frames::{Matrix, Place, TableEdit, ToolKey};
use crate::error::AppError;
use crate::state::store::AppState;
use crate::storage::{Database, Vault};

fn cell(row: u8, col: u8) -> Place {
    Place::Cell { row, col }
}

#[test]
fn a_decision_matrix_keeps_its_weights_and_scores_through_a_reload() {
    let vault = Vault::spawn(Database::in_memory().expect("in-memory db")).expect("vault");
    let mut state = AppState::fallback_seed(Some(vault.clone()));
    let frame = state.start_frame(ToolKey::DecisionMatrix, "Which laptop?", None).expect("started");
    state.add_piece(&frame, cell(1, 0), "The light one").expect("option");
    state.add_piece(&frame, cell(0, 1), "Battery").expect("criterion");
    state.add_piece(&frame, cell(1, 1), "3 — nine hours").expect("score");
    state.edit_table(&frame, &TableEdit::Weight { col: 1, weight: 4 }).expect("weighed");
    let reloaded = AppState::load_from_db(&vault).expect("reload");
    let (_, spec) = reloaded.frame(&frame).expect("a frame");
    let pieces = reloaded.frame_pieces(&frame);
    let texts: Vec<(Place, String)> = pieces.iter().map(|piece| (piece.place.clone(), reloaded.get_post(&piece.id).unwrap().content.clone())).collect();
    let matrix = Matrix::read(spec, texts.iter().map(|(place, text)| (place, text.as_str())));
    assert_eq!((matrix.weight(1), matrix.score(1, 1), matrix.total(1)), (4, Some(3), 12));
    assert!(matrix.wins(1));
}

#[test]
fn a_picked_combination_becomes_a_post_quoting_the_frame() {
    let mut state = AppState::new_in_memory();
    let frame = state.start_frame(ToolKey::ZwickyBox, "A new lamp?", None).expect("started");
    assert!(matches!(state.save_combination(&frame), Err(AppError::EmptyContent)), "nothing picked yet");
    state.add_piece(&frame, cell(0, 1), "Light").expect("part");
    let warm = state.add_piece(&frame, cell(1, 1), "Warm  glow").expect("value");
    state.add_piece(&frame, cell(0, 2), "Power").expect("part");
    let solar = state.add_piece(&frame, cell(1, 2), "Solar").expect("value");
    state.edit_table(&frame, &TableEdit::Pick { col: 1, piece: Some(warm) }).expect("picked");
    state.edit_table(&frame, &TableEdit::Pick { col: 2, piece: Some(solar) }).expect("picked");
    let id = state.save_combination(&frame).expect("saved");
    let post = state.get_post(&id).expect("the post");
    assert_eq!(post.content, "Warm glow + Solar\n\n- Light: Warm glow\n- Power: Solar");
    assert_eq!((post.quote_id.as_ref(), post.reply_to_id.as_ref()), (Some(&frame), None));
}
