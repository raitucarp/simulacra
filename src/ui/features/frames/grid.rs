//! The two-by-two grid (Eisenhower, impact–effort, hard choice, speed or quality, Cynefin):
//! the column axis on top, each row under its axis label, and a centre place, when the tool
//! has one (Cynefin's confusion), between the rows in the middle, where the four meet. Axis
//! words are `frames.tool.<key>.axis.{x_lo, x_hi, y_hi, y_lo}`.

use super::board::BoardView;
use super::labels;
use super::shape::ShapeRenderer;
use crate::domain::frames::{region_at, Place, Quadrant, Region, ToolKey};
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

/// The Grid2x2 renderer.
pub struct Grid2x2;

/// The rows of a grid, top to bottom, each its two quadrants left to right.
pub const ROWS: [[Quadrant; 2]; 2] = [[Quadrant::TopLeft, Quadrant::TopRight], [Quadrant::BottomLeft, Quadrant::BottomRight]];

/// What a grid board draws: the region of each corner by row, and the centre's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridLayout {
    pub rows: [[Option<&'static Region>; 2]; 2],
    pub centre: Option<&'static Region>,
}

/// The layout of `tool`'s grid.
pub fn grid_layout(tool: ToolKey) -> GridLayout {
    let at = |quadrant| region_at(tool, &Place::Quadrant(quadrant));
    GridLayout { rows: ROWS.map(|row| row.map(at)), centre: at(Quadrant::Centre) }
}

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

/// The slot of `region`, or an empty cell when the tool has no place there.
fn cell(region: Option<&'static Region>, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let slot = region.map(|region| super::slot::render_slot(region, board, theme));
    div().flex_1().min_w_0().flex().flex_col().children(slot)
}

fn row(label: String, regions: [Option<&'static Region>; 2], board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let line = div().flex().child(axis_label(label, LucideIcon::ArrowDown, theme));
    let cells = div().w_full().flex().items_stretch().gap(theme.spacing_sm).children(regions.map(|region| cell(region, board, theme)));
    div().w_full().flex().flex_col().gap(theme.spacing_xs).child(line).child(cells)
}

/// The centre place, a third of the board wide, in the middle between the rows.
fn centre(region: &'static Region, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    div().w_full().flex().gap(theme.spacing_sm).child(div().flex_1()).child(cell(Some(region), board, theme)).child(div().flex_1())
}

impl ShapeRenderer for Grid2x2 {
    fn render(&self, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
        let tool = board.tool;
        let layout = grid_layout(tool);
        let heads = div().w_full().flex().gap(theme.spacing_sm).child(axis_label(labels::axis(tool, "x_lo"), LucideIcon::ArrowRight, theme)).child(axis_label(labels::axis(tool, "x_hi"), LucideIcon::ArrowRight, theme));
        let [top, bottom] = layout.rows;
        let top = row(labels::axis(tool, "y_hi"), top, board, theme);
        let bottom = row(labels::axis(tool, "y_lo"), bottom, board, theme);
        let middle = layout.centre.map(|region| centre(region, board, theme));
        div().w_full().flex().flex_col().gap(theme.spacing_sm).child(heads).child(top).children(middle).child(bottom).into_any_element()
    }
}
