//! A concept map: concepts anywhere on a plane, where the user drags them (a new one takes the
//! next place of a loose grid), joined by straight arrows named by their relation.

use super::board::BoardView;
use super::map::{diagram, layout, place};
use super::map_geometry::Bend;
use super::shape::ShapeRenderer;
use crate::domain::frames::grid_spot;
use crate::theme::ThemeTokens;
use gpui_kit::*;

/// The Map renderer.
pub struct ConceptMap;

impl ShapeRenderer for ConceptMap {
    fn render(&self, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
        let placed = place(board, theme, |index, count, piece| board.map.spot(&piece.id).unwrap_or_else(|| grid_spot(index, count)));
        let square = diagram(board, &placed, Bend::Straight, None, theme);
        layout(square, None, board, theme)
    }
}
