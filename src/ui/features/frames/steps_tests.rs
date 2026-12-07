//! The Steps renderer: the "you are here" step follows the pieces in order, the conflict
//! diagram lays out every one of its places once, and every step word is in every language.

use super::board::PieceView;
use super::conflict::{COLUMNS, WAY_OUT};
use super::menus::{piece_menu, PieceTarget};
use super::steps::here_of;
use crate::domain::frames::{output_of, regions, Place, ToolKey};
use crate::domain::PostId;
use crate::i18n::Language;
use crate::ui::features::data::DataAction;
use crate::ui::menus::post_ids as ids;
use std::rc::Rc;

fn piece(place: Place) -> PieceView {
    PieceView { id: PostId::new("p"), place, text: "t".into(), author: "a".into(), linked: false, output: None }
}

#[test]
fn you_are_here_is_the_first_empty_step_and_a_loop_goes_round_again() {
    assert_eq!(here_of(ToolKey::Inversion, &[]), Some(Place::Step(0)));
    assert_eq!(here_of(ToolKey::Inversion, &[piece(Place::Step(0)), piece(Place::Step(2))]), Some(Place::Step(1)), "a skipped step is still next");
    assert_eq!(here_of(ToolKey::Sbi, &[piece(Place::Step(0)), piece(Place::Step(1)), piece(Place::Step(2))]), None);
    let round: Vec<PieceView> = (0..4).map(|index| piece(Place::Step(index))).collect();
    assert_eq!(here_of(ToolKey::OodaLoop, &round), Some(Place::Step(0)), "back to observe");
    assert_eq!(here_of(ToolKey::OodaLoop, &[piece(Place::Unplaced)]), Some(Place::Step(0)), "a loose piece fills no step");
}

#[test]
fn the_conflict_diagram_draws_each_of_its_places_once() {
    let mut drawn: Vec<&str> = COLUMNS.iter().flat_map(|keys| keys.iter().copied()).collect();
    drawn.push(WAY_OUT);
    drawn.sort_unstable();
    let mut all: Vec<&str> = regions(ToolKey::ConflictResolution).iter().map(|region| region.key).collect();
    all.sort_unstable();
    assert_eq!(drawn, all);
}

#[test]
fn an_sbi_piece_offers_its_drafted_feedback_and_an_act_piece_a_to_do() {
    let on_event: DataAction = Rc::new(|_, _, _| {});
    let target = |tool: ToolKey, place: Place| PieceTarget { frame: PostId::new("f"), tool, piece: PostId::new("p"), output: output_of(tool, &place), place };
    let ids_of = |target: &PieceTarget| piece_menu(target, &on_event).entries().map(|entry| entry.id().to_string()).collect::<Vec<_>>();
    let sbi = ids_of(&target(ToolKey::Sbi, Place::Step(2)));
    assert!(sbi.contains(&ids::FRAME_DRAFT.to_string()) && !sbi.contains(&ids::FRAME_TODO.to_string()), "{sbi:?}");
    let act = ids_of(&target(ToolKey::OodaLoop, Place::Step(3)));
    assert!(act.contains(&ids::FRAME_TODO.to_string()) && !act.contains(&ids::FRAME_DRAFT.to_string()), "{act:?}");
}

#[test]
fn every_step_word_is_in_every_language() {
    for key in ["frames.steps.here", "frames.steps.loop_back", "frames.steps.conflict", "frames.piece.draft", "frames.notice.steps_done"] {
        assert!(Language::ALL.iter().all(|language| crate::_rust_i18n_try_translate(language.code(), key).is_some()), "{key}");
    }
}
