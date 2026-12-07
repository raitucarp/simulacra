//! What a map's links add up to: the feedback loops they close, each with its R or B letter and
//! its pieces in order; on a feedback-loop board, the badge at the centre of the loop and a
//! line reading its kind from the signs against the kind the tool is about.

use super::board::BoardView;
use crate::domain::frames::{find_loops, main_loop, FeedbackLoop, LoopKind, ToolKey};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

/// The kind of loop a feedback-loop tool is about.
pub const fn expected(tool: ToolKey) -> Option<LoopKind> {
    match tool {
        ToolKey::BalancingLoop => Some(LoopKind::Balancing),
        ToolKey::ReinforcingLoop => Some(LoopKind::Reinforcing),
        _ => None,
    }
}

/// The locale key of the line reading `found` (the board's main loop) on a `tool` board.
pub fn verdict_key(tool: ToolKey, found: Option<&FeedbackLoop>) -> String {
    match (found.map(|found| found.kind), expected(tool)) {
        (None, _) => "frames.map.loop.none".to_string(),
        (Some(None), _) => "frames.map.loop.unsigned".to_string(),
        (Some(Some(kind)), Some(want)) if kind != want => format!("frames.map.loop.not_{}", want.key()),
        (Some(Some(kind)), _) => format!("frames.map.loop.is_{}", kind.key()),
    }
}

/// "R", "B" or "?" (a loop with an unsigned link, or none yet).
pub fn letter(found: Option<&FeedbackLoop>) -> &'static str {
    found.and_then(|found| found.kind).map_or("?", LoopKind::letter)
}

fn words_of(board: &BoardView<'_>, id: &PostId) -> String {
    board.pieces.iter().find(|piece| &piece.id == id).map(|piece| piece.text.clone()).unwrap_or_default()
}

/// The badge at the centre of a loop: the letter and the turning arrow.
pub fn badge(board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    let found = main_loop(&board.map.edges);
    let (size, side) = (theme.frame_badge_size.as_f32(), theme.frame_map_size.as_f32());
    let colour = match found.as_ref().and_then(|found| found.kind) {
        Some(LoopKind::Reinforcing) => theme.accent_success,
        Some(LoopKind::Balancing) => theme.accent_brand,
        None => theme.text_muted,
    };
    let letter = div().text_size(theme.font_size_xl).font_weight(FontWeight::BOLD).text_color(colour).child(letter(found.as_ref()));
    let turn = Icon::new(LucideIcon::RefreshCw).size(theme.icon_size_sm).text_color(colour);
    let disc = div().dev_id(dev_ids::FRAME_MAP_BADGE).size_full().rounded(theme.radius_full).border(theme.border_width_hairline).border_color(colour).bg(theme.bg_elevated).flex().flex_col().items_center().justify_center().child(letter).child(turn);
    div().absolute().left(px((side - size) / 2.0)).top(px((side - size) / 2.0)).w(theme.frame_badge_size).h(theme.frame_badge_size).child(disc).into_any_element()
}

fn loop_row(found: &FeedbackLoop, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let mut names: Vec<String> = found.pieces.iter().map(|id| words_of(board, id)).collect();
    names.extend(names.first().cloned());
    let letter = div().w(theme.icon_size_sm).font_weight(FontWeight::BOLD).text_color(theme.accent_brand_text).child(letter(Some(found)));
    div().flex().items_start().gap(theme.inline_gap).text_size(theme.font_size_2xs).text_color(theme.text_primary).child(letter).child(div().flex_1().min_w_0().child(names.join(" → ")))
}

/// The loops found on `board` under a heading (with the verdict on a feedback-loop board).
pub fn loops_card(board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    let loops = find_loops(&board.map.edges);
    let heading = div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(tr("frames.map.loops"));
    let verdict = expected(board.tool).map(|_| div().text_size(theme.font_size_xs).text_color(theme.text_primary).child(tr(&verdict_key(board.tool, main_loop(&board.map.edges).as_ref()))));
    let empty = loops.is_empty().then(|| div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr("frames.map.no_loops")));
    let rows = loops.iter().map(|found| loop_row(found, board, theme));
    let card = div().p(theme.card_padding).rounded(theme.radius_md).bg(theme.bg_card).border(theme.border_width_hairline).border_color(theme.border_subtle);
    card.flex().flex_col().gap(theme.spacing_xs).children(verdict).child(heading).children(empty).children(rows).into_any_element()
}
