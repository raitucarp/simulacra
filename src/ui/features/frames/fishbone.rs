//! The fishbone (Ishikawa): the problem is the head on the right, the spine runs to it, and
//! the cause categories are bones, half above the spine and half below, each joined to it.
//! A bone holds its causes, their deeper causes branching to the right.

use super::board::BoardView;
use crate::domain::frames::{regions, Region};
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

/// One bone: its slot and the line joining it to the spine (below it when `above`).
fn bone(region: &Region, above: bool, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let slot = div().flex_none().min_w(theme.frame_gallery_card_width).child(super::slot::render_slot(region, board, theme));
    let stub = div().flex_none().w(theme.border_width_threadline).h(theme.frame_bone_length).bg(theme.border_strong);
    let column = div().flex_none().flex().flex_col().items_center();
    if above { column.child(slot).child(stub) } else { column.child(stub).child(slot) }
}

/// A row of bones, above or below the spine.
fn bones(regions: &[Region], above: bool, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let row = div().flex().gap(theme.spacing_md).px(theme.spacing_md).children(regions.iter().map(|region| bone(region, above, board, theme)));
    if above { row.items_end() } else { row.items_start() }
}

/// The bones above the spine (the first half, the larger when odd) and below it.
pub fn sides(all: &[Region]) -> (&[Region], &[Region]) {
    all.split_at(all.len().div_ceil(2))
}

/// The whole fish: the bones on either side of the spine, then the head.
pub fn fishbone(board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let (top, bottom) = sides(regions(board.tool));
    let spine = div().w_full().h(theme.border_width_threadline).bg(theme.border_strong);
    let body = div().flex_none().flex().flex_col().child(bones(top, true, board, theme)).child(spine).child(bones(bottom, false, board, theme));
    let neck = div().flex_none().w(theme.frame_bone_length).h(theme.border_width_threadline).bg(theme.border_strong);
    let tip = Icon::new(LucideIcon::ArrowRight).size(theme.icon_size_sm).text_color(theme.border_strong);
    div().flex().items_center().child(body).child(neck).child(tip).child(super::tree::root_card(board, "head", theme))
}
