//! Shape renderers: one per [`Shape`], each drawing a board from its [`BoardView`].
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
use super::tree::Tree;
use crate::domain::frames::Shape;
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
        Shape::Tree => &Tree,
    }
}

