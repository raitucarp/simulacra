//! A piece on a board: its first line and who wrote it (a link mark on a linked post), the
//! selected one outlined. Clicking shows its thread in the inspector; dragging it onto another
//! place moves it; its "…" menu moves it, turns it into a to-do or takes it off the board.

use crate::ui::components::NamedButton;
use super::board::{BoardView, PieceView};
use super::drag::DraggedPiece;
use super::{press, FrameEvent};
use crate::theme::ThemeTokens;
use crate::ui::components::{observed, KeyboardStop};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::render_menu;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

fn menu_button(piece: &PieceView, board: &BoardView<'_>) -> impl IntoElement {
    let target = super::menus::PieceTarget { frame: board.frame.clone(), tool: board.tool, piece: piece.id.clone(), place: piece.place.clone(), output: piece.output };
    let on_event = board.on_event.clone();
    Button::new(dev_ids::item(dev_ids::FRAME_PIECE_MENU, piece.id.as_str())).ghost().small().icon(Icon::new(LucideIcon::Ellipsis)).named(rust_i18n::t!("a11y.more_actions").to_string()).dropdown_menu(move |menu, window, cx| render_menu(menu, &super::menus::piece_menu(&target, &on_event), window, cx))
}

fn byline(piece: &PieceView, theme: &ThemeTokens) -> Div {
    let link = piece.linked.then(|| Icon::new(LucideIcon::Link2).size(theme.icon_size_sm).text_color(theme.text_muted));
    div().flex().items_center().gap(theme.inline_gap).text_size(theme.font_size_2xs).text_color(theme.text_muted).children(link).child(piece.author.clone())
}

/// The card of `piece` on `board`.
pub fn piece_card(piece: &PieceView, board: &BoardView<'_>, theme: &ThemeTokens) -> impl IntoElement {
    let selected = board.selected.as_ref() == Some(&piece.id);
    let text = div().text_size(theme.font_size_sm).line_height(relative(theme.line_height_body)).text_color(theme.text_primary).child(piece.text.clone());
    let words = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(text).child(byline(piece, theme));
    let hover = theme.hover_bg;
    let dragged = DraggedPiece { frame: board.frame.clone(), piece: piece.id.clone(), from: piece.place.clone(), text: piece.text.clone(), theme: theme.clone() };
    let card = div()
        .id(dev_ids::item(dev_ids::FRAME_PIECE, piece.id.as_str()))
        .w_full()
        .p(theme.spacing_sm)
        .rounded(theme.radius_sm)
        .bg(theme.bg_elevated)
        .border(theme.border_width_hairline)
        .border_color(if selected { theme.accent_brand } else { theme.border_subtle })
        .hover(move |style| style.bg(hover))
        .cursor_pointer()
        .pressable(theme, piece.text.clone(), press(&board.on_event, FrameEvent::Select(piece.id.clone())))
        .aria_selected(selected)
        .flex()
        .items_start()
        .gap(theme.inline_gap)
        .child(words)
        .child(menu_button(piece, board));
    observed(card.on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone())))
}
