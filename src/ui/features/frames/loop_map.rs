//! A feedback loop: its variables round a ring in the order the loop runs, each arrow arcing
//! out to the next, + or −, and at the centre the loop's badge, R or B as read from the signs.
//! Beside it, a line saying whether the signs make the kind of loop the tool is about.

use super::board::{BoardView, PieceView};
use super::map::{diagram, layout, place};
use super::map_geometry::Bend;
use super::shape::ShapeRenderer;
use crate::domain::frames::{main_loop, ring_spot};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use gpui_kit::*;

/// The LoopMap renderer.
pub struct LoopDiagram;

/// The ring's radius, as a share of the square's side.
pub const RING: f32 = 0.34;

/// The pieces in ring order: the main loop's in the order it runs, then the rest as listed.
pub fn ring_order(board: &BoardView<'_>) -> Vec<PostId> {
    let mut order: Vec<PostId> = main_loop(&board.map.edges).map(|found| found.pieces).unwrap_or_default();
    order.retain(|id| board.pieces.iter().any(|piece| &piece.id == id));
    for piece in &board.pieces {
        if !order.contains(&piece.id) {
            order.push(piece.id.clone());
        }
    }
    order
}

impl ShapeRenderer for LoopDiagram {
    fn render(&self, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
        let order = ring_order(board);
        let index_of = |piece: &PieceView| order.iter().position(|id| id == &piece.id).unwrap_or_default();
        let placed = place(board, theme, |_, count, piece| ring_spot(index_of(piece), count, RING));
        let square = diagram(board, &placed, Bend::Arc, Some(super::map_loops::badge(board, theme)), theme);
        layout(square, Some(super::map_loops::loops_card(board, theme)), board, theme)
    }
}
