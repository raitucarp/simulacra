//! The two-by-two grid (Eisenhower; later impact–effort, hard choice, speed or quality and
//! Cynefin): the column axis on top, each row under its axis label, and a centre place, when
//! the tool has one, across the bottom. Axis words are `frames.tool.<key>.axis.{x_lo, x_hi,
//! y_hi, y_lo}`.

use super::board::BoardView;
use super::labels;
use super::shape::ShapeRenderer;
use crate::domain::frames::{region_at, Place, Quadrant};
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

/// The Grid2x2 renderer.
pub struct Grid2x2;

fn axis_label(text: String, icon: LucideIcon, theme: &ThemeTokens) -> Div {
    div()
        .flex_1()
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .text_size(theme.font_size_2xs)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.text_muted)
        .child(Icon::new(icon).size(theme.icon_size_sm).text_color(theme.text_muted))
        .child(text)
}

/// The slot at `quadrant`, or an empty cell when the tool has no place there.
fn cell(quadrant: Quadrant, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let slot = region_at(board.tool, &Place::Quadrant(quadrant)).map(|region| super::slot::render_slot(region, board, theme));
    div().flex_1().min_w_0().flex().flex_col().children(slot)
}

fn row(label: String, quadrants: [Quadrant; 2], board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let line = div().flex().child(axis_label(label, LucideIcon::ArrowDown, theme));
    let cells = div().w_full().flex().items_stretch().gap(theme.spacing_sm).children(quadrants.map(|q| cell(q, board, theme)));
    div().w_full().flex().flex_col().gap(theme.spacing_xs).child(line).child(cells)
}

impl ShapeRenderer for Grid2x2 {
    fn render(&self, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
        let tool = board.tool;
        let heads = div().w_full().flex().gap(theme.spacing_sm).child(axis_label(labels::axis(tool, "x_lo"), LucideIcon::ArrowRight, theme)).child(axis_label(labels::axis(tool, "x_hi"), LucideIcon::ArrowRight, theme));
        let top = row(labels::axis(tool, "y_hi"), [Quadrant::TopLeft, Quadrant::TopRight], board, theme);
        let bottom = row(labels::axis(tool, "y_lo"), [Quadrant::BottomLeft, Quadrant::BottomRight], board, theme);
        let centre = region_at(tool, &Place::Quadrant(Quadrant::Centre)).map(|region| super::slot::render_slot(region, board, theme));
        div().w_full().flex().flex_col().gap(theme.spacing_sm).child(heads).child(top).child(bottom).children(centre).into_any_element()
    }
}
