//! A frame post on the canvas. Close in, its card shows a small preview of its board: the
//! tool's picture, its name, how many pieces it holds and, when there is room, "Open board".
//! Far out or folded it stays an ordinary compact card. Opening it (double click, the button
//! or the card's menu) shows the full board, as everywhere else in the app.

use super::events::{CanvasData, CanvasEvent, CardInfo};
use super::panel::CanvasPanel;
use crate::domain::canvas::Detail;
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::features::frames::{art, labels};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;

/// The share of a card's width the board picture may take.
const ART_SHARE: f32 = 0.4;

/// How a card is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NodeLook {
    /// The post's words: any ordinary post, and a frame far out or folded.
    Plain,
    /// The frame's board preview; `open` when "Open board" has room.
    Board { open: bool },
}

/// How the card of `info` is drawn at `detail`: a frame shows its board once its byline
/// would show, with the button only when the whole card shows.
pub(super) fn node_look(info: Option<&CardInfo>, detail: Detail) -> NodeLook {
    match info.and_then(|info| info.frame) {
        Some(_) if detail.shows_byline() => NodeLook::Board { open: detail == Detail::Full },
        _ => NodeLook::Plain,
    }
}

/// What opening the card of `post` asks for: a frame's board, any other post's thread.
pub(super) fn open_event(data: &CanvasData, post: PostId) -> CanvasEvent {
    if data.cards.get(&post).is_some_and(|info| info.frame.is_some()) {
        CanvasEvent::OpenFrame(post)
    } else {
        CanvasEvent::OpenPost(post)
    }
}

/// Width of the board picture on a card `card_width` pixels wide, never wider than `widest`.
pub(super) fn art_width(card_width: f32, widest: f32) -> f32 {
    (card_width * ART_SHARE).min(widest).max(0.0)
}

/// "Open board"; it keeps its press, so the board does not start dragging the card.
fn open_button(post: &PostId, panel: &WeakEntity<CanvasPanel>, theme: &ThemeTokens) -> Div {
    let (panel, target) = (panel.clone(), post.clone());
    let button = Button::new(dev_ids::item(dev_ids::CANVAS_FRAME_OPEN, post.as_str())).outline().small().icon(Icon::new(LucideIcon::LayoutGrid)).label(t!("frames.card.open").to_string()).on_click(move |_, _, cx| {
        let _ = panel.update(cx, |_, cx| cx.emit(CanvasEvent::OpenFrame(target.clone())));
    });
    div().flex().pt(theme.spacing_2xs).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(button)
}

/// The board preview of the frame card `info` (an empty block for any other post), on a card
/// `width` pixels wide.
pub(super) fn board_preview(post: &PostId, info: &CardInfo, open: bool, width: f32, panel: &WeakEntity<CanvasPanel>, theme: &ThemeTokens) -> Stateful<Div> {
    let id = dev_ids::item(dev_ids::CANVAS_FRAME_NODE, post.as_str());
    let Some(frame) = info.frame else { return div().id(id) };
    let picture = div().flex_none().child(art::tool_picture(frame.tool, px(art_width(width, theme.frame_preview_art_width.as_f32()))));
    let title = div().truncate().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(info.title.clone());
    let name = div().truncate().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.accent_brand_text).child(labels::tool_name(frame.tool));
    let count = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(labels::piece_count(frame.pieces));
    let words = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(name).child(count).children(open.then(|| open_button(post, panel, theme)));
    let board = div().flex().items_center().gap(theme.control_gap).p(theme.spacing_xs).rounded(theme.radius_sm).bg(theme.bg_callout).child(picture).child(words);
    div().id(id).flex().flex_col().gap(theme.spacing_xs).min_w_0().child(title).child(board)
}

impl CanvasPanel {
    /// Whether the first selected card is a frame (its menu offers "Open board").
    pub(super) fn frame_selected(&self) -> bool {
        self.selection.first().and_then(|post| self.data.cards.get(post)).is_some_and(|info| info.frame.is_some())
    }
}
