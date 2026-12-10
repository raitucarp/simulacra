//! The step-flow board (productive thinking, inversion, SBI, the OODA loop): numbered steps
//! side by side, left to right, joined by arrows, with the next step to work on marked "you
//! are here". The OODA loop adds the arrow back to its first step; the conflict diagram has
//! its own layout ([`super::conflict`]) built from the same steps. Words are
//! `frames.steps.*`.

use super::board::{BoardView, PieceView};
use super::labels;
use super::shape::ShapeRenderer;
use crate::domain::frames::{next_step, regions, steps, Place, Region, ToolKey};
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

/// The Steps renderer.
pub struct Steps;

/// The place of the step to work on next on a `tool` board holding `pieces` (none once every
/// step of a tool that does not loop holds a piece).
pub fn here_of(tool: ToolKey, pieces: &[PieceView]) -> Option<Place> {
    next_step(tool, |place| pieces.iter().any(|piece| &piece.place == place)).map(|region| region.place.clone())
}

/// What follows a step on its header line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connector {
    /// An arrow on to the next step.
    Next,
    /// Nothing (the last step, or a layout drawing its own arrows).
    None,
}

/// A step's number, filled with the accent while it is the step to work on.
fn marker(number: usize, here: bool, theme: &ThemeTokens) -> Div {
    let dot = div().flex_none().size(theme.frame_step_marker_size).rounded(theme.radius_full).flex().items_center().justify_center().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD);
    let dot = if here { dot.bg(theme.accent_brand_fill).text_color(theme.on_accent) } else { dot.bg(theme.bg_elevated).border(theme.border_width_hairline).border_color(theme.border_subtle).text_color(theme.text_muted) };
    dot.child(number.to_string())
}

/// "You are here", beside the step to work on.
fn here_mark(theme: &ThemeTokens) -> Div {
    let icon = Icon::new(LucideIcon::MapPin).size(theme.icon_size_sm).text_color(theme.accent_brand_text);
    let mark = div().flex_none().flex().items_center().gap(theme.inline_gap).text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.accent_brand_text).child(icon).child(tr("frames.steps.here"));
    div().flex_none().child(mark.dev_id(dev_ids::FRAME_STEP_HERE))
}

/// A step's header line: its number, "you are here" when it is next, and its connector.
fn header(number: usize, here: bool, connector: Connector, theme: &ThemeTokens) -> Div {
    let line = (connector == Connector::Next).then(|| div().flex_1().min_w_0().h(theme.border_width_threadline).bg(theme.border_subtle));
    let arrow = (connector == Connector::Next).then(|| Icon::new(LucideIcon::ArrowRight).size(theme.icon_size_sm).text_color(theme.text_muted));
    div().w_full().flex().items_center().gap(theme.inline_gap).child(marker(number, here, theme)).children(here.then(|| here_mark(theme))).children(line).children(arrow)
}

/// One step: its header line over its slot. `number` counts from one.
pub fn step(region: &Region, number: usize, here: bool, connector: Connector, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let column = div().w_full().flex().flex_col().gap(theme.spacing_xs).child(header(number, here, connector, theme)).child(super::slot::render_slot(region, board, theme));
    div().w_full().child(column.dev_id(dev_ids::item(dev_ids::FRAME_STEP, region.key)))
}

/// The arrow back to the first step, under a loop's steps.
fn loop_back(board: &BoardView<'_>, theme: &ThemeTokens) -> Option<Div> {
    let first = regions(board.tool).first()?;
    let words = rust_i18n::t!("frames.steps.loop_back", step = labels::region_name(board.tool, first.key)).to_string();
    let icon = Icon::new(LucideIcon::RotateCcw).size(theme.icon_size_sm).text_color(theme.text_muted);
    let line = div().flex_1().min_w_0().h(theme.border_width_threadline).bg(theme.border_subtle);
    let words = div().flex_none().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(words);
    Some(div().w_full().flex().items_center().gap(theme.inline_gap).child(icon).child(words).child(line))
}

impl ShapeRenderer for Steps {
    fn render(&self, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
        if board.tool == ToolKey::ConflictResolution {
            return super::conflict::render(board, theme);
        }
        let here = here_of(board.tool, &board.pieces);
        let all = regions(board.tool);
        let columns = all.iter().enumerate().map(|(index, region)| {
            let connector = if index + 1 < all.len() { Connector::Next } else { Connector::None };
            div().flex_1().min_w(theme.frame_step_min_width).child(step(region, index + 1, here.as_ref() == Some(&region.place), connector, board, theme))
        });
        let row = div().w_full().flex().flex_wrap().items_start().gap(theme.spacing_sm).children(columns);
        let back = steps::loops(board.tool).then(|| loop_back(board, theme)).flatten();
        div().w_full().flex().flex_col().gap(theme.spacing_sm).child(row).children(back).into_any_element()
    }
}
