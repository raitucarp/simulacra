//! One place of a board: its picture, name and hint, an "Ask an agent" button, its pieces,
//! and the inline "write a piece here" (a field while it is being written in). An empty slot
//! shows the empty-slot picture and what the place waits for; a piece dropped on a slot moves
//! there.

use crate::ui::components::NamedButton;
use super::board::BoardView;
use super::{labels, send, FrameEvent};
use crate::domain::frames::Region;
use crate::theme::ThemeTokens;
use crate::ui::components::observed;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

fn head(region: &Region, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let picture = div().flex_none().child(super::art::place_picture(board.tool, &region.place, theme.frame_slot_art_width));
    let name = div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(labels::region_name(board.tool, region.key));
    let hint = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(labels::region_hint(board.tool, region.key));
    let words = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(name).child(hint);
    let event = FrameEvent::AskAgents { frame: board.frame.clone(), place: Some(region.place.clone()) };
    let ask = Button::new(dev_ids::item(dev_ids::FRAME_SLOT_ASK, region.key)).ghost().small().icon(Icon::new(LucideIcon::Sparkles)).named(tr("frames.board.ask_slot")).disabled(!board.can_ask).on_click(send(&board.on_event, event));
    div().flex().items_center().gap(theme.control_gap).child(picture).child(words).child(ask)
}

/// The field of a slot being written in, with Add and Cancel.
pub(super) fn field(input: &Entity<InputState>, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let add = Button::new(dev_ids::FRAME_WRITE_ADD).primary().xsmall().label(tr("frames.board.add")).on_click(send(&board.on_event, FrameEvent::SubmitPiece));
    let cancel = Button::new(dev_ids::FRAME_WRITE_CANCEL).ghost().xsmall().label(tr("frames.board.cancel")).on_click(send(&board.on_event, FrameEvent::CancelWrite));
    div().flex().flex_col().gap(theme.spacing_xs).child(Input::new(input).small()).child(div().flex().justify_end().gap(theme.control_gap).child(cancel).child(add))
}

/// "Write a piece here", with the empty-slot picture while the slot holds nothing.
fn write_here(region: &Region, empty: bool, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let button = Button::new(dev_ids::item(dev_ids::FRAME_SLOT_WRITE, region.key)).ghost().small().icon(Icon::new(LucideIcon::Plus)).label(tr("frames.board.write")).on_click(send(&board.on_event, FrameEvent::WriteIn(region.place.clone())));
    let picture = empty.then(|| div().flex_none().child(super::art::empty_slot_picture(theme)));
    let note = empty.then(|| div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(labels::region_empty(board.tool, region.key)));
    div().flex().items_center().gap(theme.control_gap).children(picture).child(div().flex().flex_col().gap(theme.spacing_3xs).children(note).child(div().flex().child(button)))
}

/// The slot of `region` on `board`.
pub fn render_slot(region: &Region, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let pieces: Vec<_> = board.at(&region.place).map(|piece| super::branch::piece_node(piece, board, theme)).collect();
    let bottom = match board.writing_at(&region.place) {
        Some(input) => field(input, board, theme),
        None => write_here(region, pieces.is_empty(), board, theme),
    };
    let body = div().flex().flex_col().gap(theme.spacing_xs).children(pieces).child(bottom);
    let slot = div()
        .w_full()
        .min_h(theme.frame_slot_min_height)
        .p(theme.card_padding)
        .rounded(theme.radius_md)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .flex()
        .flex_col()
        .gap(theme.spacing_sm)
        .child(head(region, board, theme))
        .child(body);
    let slot = super::drag::drop_target(slot.id(dev_ids::item(dev_ids::FRAME_SLOT, region.key)), &board.frame, &region.place, &board.on_event, theme);
    div().w_full().child(observed(slot))
}
