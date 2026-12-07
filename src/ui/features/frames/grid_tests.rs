//! The grid renderer and dragging: every place of a grid tool is drawn exactly once (the
//! centre between the rows), each grid has its axis and empty-slot words in every language,
//! and a dropped piece moves only within its own board, to another place.

use super::drag::{drop_move, DraggedPiece};
use super::grid::{grid_layout, ROWS};
use super::FrameEvent;
use crate::domain::frames::{regions, Place, Quadrant, Shape, ToolKey, READY};
use crate::domain::PostId;
use crate::i18n::Language;
use crate::theme::ThemeTokens;

fn has(key: &str) -> bool {
    Language::ALL.iter().all(|language| crate::_rust_i18n_try_translate(language.code(), key).is_some())
}

fn grids() -> impl Iterator<Item = ToolKey> {
    READY.iter().copied().filter(|tool| tool.shape() == Shape::Grid2x2)
}

#[test]
fn the_grid_draws_every_place_of_its_tool_once() {
    assert!(grids().count() >= 5);
    for tool in grids() {
        let layout = grid_layout(tool);
        let mut drawn: Vec<&str> = layout.rows.iter().flatten().flatten().map(|region| region.key).collect();
        drawn.extend(layout.centre.map(|region| region.key));
        let mut listed: Vec<&str> = regions(tool).iter().map(|region| region.key).collect();
        drawn.sort_unstable();
        listed.sort_unstable();
        assert_eq!(drawn, listed, "{tool:?}");
        for (row, quadrants) in layout.rows.iter().zip(ROWS) {
            for (region, quadrant) in row.iter().zip(quadrants) {
                assert_eq!(region.map(|region| &region.place), Some(&Place::Quadrant(quadrant)), "{tool:?} {quadrant:?}");
            }
        }
    }
}

#[test]
fn only_cynefin_draws_a_centre() {
    assert_eq!(grid_layout(ToolKey::Cynefin).centre.map(|region| region.key), Some("confusion"));
    assert!(grids().filter(|tool| *tool != ToolKey::Cynefin).all(|tool| grid_layout(tool).centre.is_none()));
}

#[test]
fn every_grid_names_its_axes_and_says_what_each_empty_place_waits_for() {
    for tool in grids() {
        for end in ["x_lo", "x_hi", "y_hi", "y_lo"] {
            assert!(has(&format!("frames.tool.{}.axis.{end}", tool.key())), "{tool:?} {end}");
        }
    }
    for tool in [ToolKey::ImpactEffort, ToolKey::HardChoice, ToolKey::SpeedOrQuality, ToolKey::Cynefin] {
        assert!(has(&format!("palette.cmd.frame_{}", tool.key())) && has(&format!("palette.cmd.frame_{}_keywords", tool.key())), "{tool:?}");
        for region in regions(tool) {
            assert!(has(&format!("frames.tool.{}.place.{}.empty", tool.key(), region.key)), "{tool:?} {}", region.key);
        }
    }
}

fn dragged(frame: &str, from: Place) -> DraggedPiece {
    DraggedPiece { frame: PostId::new(frame), piece: PostId::new("piece"), from, text: "Fix the login".into(), theme: ThemeTokens::default() }
}

#[test]
fn a_dropped_piece_moves_to_another_place_of_its_own_board() {
    let (frame, top, centre) = (PostId::new("frame"), Place::Quadrant(Quadrant::TopLeft), Place::Quadrant(Quadrant::Centre));
    let moved = drop_move(&dragged("frame", top.clone()), &frame, &centre);
    assert_eq!(moved, Some(FrameEvent::Move { frame: frame.clone(), piece: PostId::new("piece"), place: centre.clone() }));
    assert_eq!(drop_move(&dragged("frame", Place::Unplaced), &frame, &top).map(|_| ()), Some(()), "a piece in the tray can be placed");
    assert_eq!(drop_move(&dragged("frame", top.clone()), &frame, &top), None, "dropped where it already sits");
    assert_eq!(drop_move(&dragged("other", top), &frame, &centre), None, "a piece of another board");
}
