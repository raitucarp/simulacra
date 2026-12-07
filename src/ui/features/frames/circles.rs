//! Connection circles: the elements round a circle, each cause joined to its effect by an
//! arrow curving through the circle, + or −; beside them, the loops the arrows close.

use super::board::BoardView;
use super::map::{diagram, layout, place};
use super::map_geometry::Bend;
use super::shape::ShapeRenderer;
use crate::domain::frames::ring_spot;
use crate::theme::ThemeTokens;
use gpui_kit::*;

/// The Circle renderer.
pub struct Circles;

/// The ring's radius, as a share of the square's side.
pub const RING: f32 = 0.36;
const CENTRE: f32 = 0.5;

/// The faint circle the elements sit on.
fn ring(theme: &ThemeTokens) -> AnyElement {
    let side = theme.frame_map_size.as_f32();
    let (offset, diameter) = ((CENTRE - RING) * side, 2.0 * RING * side);
    div().absolute().left(px(offset)).top(px(offset)).w(px(diameter)).h(px(diameter)).rounded(theme.radius_full).border(theme.border_width_hairline).border_color(theme.border_subtle).into_any_element()
}

impl ShapeRenderer for Circles {
    fn render(&self, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
        let placed = place(board, theme, |index, count, _| ring_spot(index, count, RING));
        let square = diagram(board, &placed, Bend::Chord, Some(ring(theme)), theme);
        layout(square, Some(super::map_loops::loops_card(board, theme)), board, theme)
    }
}
