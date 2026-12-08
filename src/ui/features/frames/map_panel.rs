//! Beside and under a map: the hint under the square (how to draw a link, or, while one is
//! being drawn, what to click next and Cancel), the links agents suggested with their reasons
//! (Keep or Drop each), and the field for a link's own words.

use super::board::BoardView;
use super::map::MapEvent;
use super::{send, FrameEvent};
use crate::domain::frames::{link_style, LinkStyle, LinkSuggestion, PieceLink, Shape};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

fn muted(text: String, theme: &ThemeTokens) -> Div {
    div().text_size(theme.font_size_2xs).line_height(relative(theme.line_height_body)).text_color(theme.text_muted).child(text)
}

fn heading(text: String, theme: &ThemeTokens) -> Div {
    div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(text)
}

/// The locale key of the hint under a map.
pub fn hint_key(board: &BoardView<'_>) -> &'static str {
    match (board.map.linking.is_some(), link_style(board.tool), board.tool.shape()) {
        (true, Some(LinkStyle::Signed), _) => "frames.map.linking_signed",
        (true, _, _) => "frames.map.linking_labelled",
        (false, _, Shape::Map) => "frames.map.hint_concept",
        (false, Some(LinkStyle::Signed), _) => "frames.map.hint_signed",
        (false, _, _) => "frames.map.hint_labelled",
    }
}

/// The hint under the square, with Cancel while a link is being drawn.
pub fn hint(board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let cancel = board.map.linking.as_ref().map(|_| Button::new(dev_ids::FRAME_MAP_CANCEL).ghost().xsmall().icon(Icon::new(LucideIcon::X)).label(tr("frames.board.cancel")).on_click(send(&board.on_event, FrameEvent::Map(MapEvent::CancelLink))));
    let icon = Icon::new(LucideIcon::Link2).size(theme.icon_size_sm).text_color(theme.text_muted);
    div().w(theme.frame_map_size).flex().items_center().gap(theme.inline_gap).child(icon).child(muted(tr(hint_key(board)), theme).flex_1()).children(cancel)
}

/// The first line of piece `id` on `board`.
fn words_of(board: &BoardView<'_>, id: &PostId) -> String {
    board.pieces.iter().find(|piece| &piece.id == id).map(|piece| piece.text.clone()).unwrap_or_default()
}

/// "From → To (+)" or "From → To: leads to".
pub fn link_line(board: &BoardView<'_>, link: &PieceLink) -> String {
    let (from, to, words) = (words_of(board, &link.from), words_of(board, &link.to), super::map_chip::chip_words(link));
    match link.sign {
        Some(_) => format!("{from} → {to} ({words})"),
        None => format!("{from} → {to}: {words}"),
    }
}

fn suggestion_row(piece: &PostId, suggestion: &LinkSuggestion, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let link = suggestion.link(piece);
    let keep = Button::new(dev_ids::item(dev_ids::FRAME_MAP_KEEP, piece.as_str())).primary().xsmall().icon(Icon::new(LucideIcon::Check)).label(tr("frames.map.keep")).on_click(send(&board.on_event, FrameEvent::Map(MapEvent::Keep(piece.clone()))));
    let drop = Button::new(dev_ids::item(dev_ids::FRAME_MAP_DROP, piece.as_str())).ghost().xsmall().icon(Icon::new(LucideIcon::X)).label(tr("frames.map.drop")).on_click(send(&board.on_event, FrameEvent::Map(MapEvent::Drop(piece.clone()))));
    let line = div().text_size(theme.font_size_xs).text_color(theme.text_primary).child(link_line(board, &link));
    let why = (!suggestion.why.is_empty()).then(|| muted(suggestion.why.clone(), theme));
    let words = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(line).children(why);
    div().flex().items_center().gap(theme.control_gap).child(words).child(drop).child(keep)
}

fn suggestions(board: &BoardView<'_>, theme: &ThemeTokens) -> Option<Div> {
    let rows: Vec<Div> = board.map.suggestions.iter().map(|(piece, suggestion)| suggestion_row(piece, suggestion, board, theme)).collect();
    (!rows.is_empty()).then(|| div().flex().flex_col().gap(theme.spacing_xs).child(heading(tr("frames.map.suggested"), theme)).children(rows))
}

fn naming(board: &BoardView<'_>, theme: &ThemeTokens) -> Option<Div> {
    let (id, input) = board.map.naming?;
    let link = board.map.edges.iter().find(|edge| edge.id == id)?;
    let save = Button::new(dev_ids::FRAME_MAP_NAME_SAVE).primary().xsmall().label(tr("frames.map.save")).on_click(send(&board.on_event, FrameEvent::Map(MapEvent::SaveName)));
    let cancel = Button::new(dev_ids::FRAME_MAP_NAME_CANCEL).ghost().xsmall().label(tr("frames.board.cancel")).on_click(send(&board.on_event, FrameEvent::Map(MapEvent::CancelName)));
    let buttons = div().flex().justify_end().gap(theme.control_gap).child(cancel).child(save);
    Some(div().flex().flex_col().gap(theme.spacing_xs).child(heading(tr("frames.map.own_words"), theme)).child(muted(link_line(board, link), theme)).child(Input::new(input).small()).child(buttons))
}

/// The suggestions and the field for a link's own words, when there are any.
pub fn panel(board: &BoardView<'_>, theme: &ThemeTokens) -> Option<AnyElement> {
    let (suggested, naming) = (suggestions(board, theme), naming(board, theme));
    if suggested.is_none() && naming.is_none() {
        return None;
    }
    let card = div().p(theme.card_padding).rounded(theme.radius_md).bg(theme.bg_card).border(theme.border_width_hairline).border_color(theme.border_subtle);
    Some(card.flex().flex_col().gap(theme.spacing_sm).children(naming).children(suggested).into_any_element())
}
