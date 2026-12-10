//! A piece as a small card on a map, centred on its spot: its first line and a link handle.
//! Clicking a card shows its thread, or, while a link is being drawn, ends the link there
//! (clicking the card it starts from stops drawing). On a concept map a card can be dragged.

use crate::ui::components::NamedButton;
use super::board::BoardView;
use super::map::{MapEvent, Placed};
use super::{send, FrameEvent};
use crate::theme::ThemeTokens;
use crate::ui::components::{DevId, KeyboardStop};
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

/// What a click on the card of `placed` does.
pub fn click_event(placed: &Placed<'_>, board: &BoardView<'_>) -> FrameEvent {
    let id = &placed.piece.id;
    match board.map.linking.as_ref() {
        Some(from) if from == id => FrameEvent::Map(MapEvent::CancelLink),
        Some(_) => FrameEvent::Map(MapEvent::FinishLink(id.clone())),
        None => FrameEvent::Select(id.clone()),
    }
}

fn handle(placed: &Placed<'_>, board: &BoardView<'_>) -> Button {
    let id = &placed.piece.id;
    let event = FrameEvent::Map(MapEvent::StartLink(id.clone()));
    Button::new(dev_ids::item(dev_ids::FRAME_MAP_LINK, id.as_str())).ghost().small().icon(Icon::new(LucideIcon::Link2)).named(tr("frames.map.link_from")).on_click(send(&board.on_event, event))
}

fn edge_colour(placed: &Placed<'_>, board: &BoardView<'_>, theme: &ThemeTokens) -> Rgba {
    let id = &placed.piece.id;
    match board.map.linking.as_ref() {
        Some(from) if from == id => theme.accent_brand,
        Some(_) => theme.accent_brand_border,
        None if board.selected.as_ref() == Some(id) => theme.accent_brand,
        None => theme.border_subtle,
    }
}

/// The card of `placed` on `board`'s map.
pub fn node_card(placed: &Placed<'_>, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    let (width, height) = (theme.frame_node_width, theme.frame_node_height);
    let (left, top) = (placed.at.0 - width.as_f32() / 2.0, placed.at.1 - height.as_f32() / 2.0);
    let text = div().flex_1().min_w_0().overflow_hidden().text_size(theme.font_size_2xs).line_height(relative(theme.line_height_body)).text_color(theme.text_primary).line_clamp(2).child(placed.piece.text.clone());
    let hover = theme.hover_bg;
    let card = div()
        .dev_id(dev_ids::item(dev_ids::FRAME_MAP_NODE, placed.piece.id.as_str()))
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(width)
        .h(height)
        .px(theme.spacing_xs)
        .rounded(theme.radius_sm)
        .bg(theme.bg_elevated)
        .border(theme.border_width_hairline)
        .border_color(edge_colour(placed, board, theme))
        .hover(move |style| style.bg(hover))
        .cursor_pointer()
        .pressable(theme, crate::ui::components::keyboard_stop::spoken_excerpt(&placed.piece.text), super::press(&board.on_event, click_event(placed, board)))
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .child(text)
        .child(handle(placed, board));
    super::map_drag::grab(card, placed, board).into_any_element()
}
