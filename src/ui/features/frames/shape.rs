//! Shape renderers: one per [`Shape`], each drawing a board from its [`BoardView`]. A shape
//! without its own renderer yet uses [`Columns`]: one column per fixed place, side by side, so
//! a new tool works as soon as its places are listed.
//!
//! To add a shape: a unit struct implementing [`ShapeRenderer`] in its own file, returned
//! from [`renderer`]. Draw places with [`super::slot::render_slot`] so every slot keeps its
//! picture, inline writing and agent button; use width (columns, grids, sideways trees),
//! never one tall column.

use super::board::BoardView;
use super::grid::Grid2x2;
use super::perspectives::Perspectives;
use super::table::Table;
use super::{circles::Circles, concept::ConceptMap, loop_map::LoopDiagram};
use super::levels::Levels;
use super::steps::Steps;
use crate::domain::frames::{regions, Shape};
use crate::theme::ThemeTokens;
use gpui_kit::*;

/// Draws one shape of board.
pub trait ShapeRenderer {
    fn render(&self, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement;
}

/// The renderer of `shape`.
pub fn renderer(shape: Shape) -> &'static dyn ShapeRenderer {
    match shape {
        Shape::Grid2x2 => &Grid2x2,
        Shape::Perspectives => &Perspectives,
        Shape::Table => &Table,
        Shape::Circle => &Circles,
        Shape::LoopMap => &LoopDiagram,
        Shape::Map => &ConceptMap,
        Shape::Levels => &Levels,
        Shape::Steps => &Steps,
        _ => &Columns,
    }
}

/// Every fixed place of the tool as a column, side by side (wrapping on narrow boards).
pub struct Columns;

impl ShapeRenderer for Columns {
    fn render(&self, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
        let slots = regions(board.tool).iter().map(|region| div().flex_1().min_w(theme.frame_gallery_card_width).child(super::slot::render_slot(region, board, theme)));
        div().w_full().flex().flex_wrap().items_start().gap(theme.spacing_sm).children(slots).into_any_element()
    }
}
