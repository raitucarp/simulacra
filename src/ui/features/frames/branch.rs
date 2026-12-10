//! A piece on a tree board, with its branches drawn sideways: the card, its controls (write
//! a piece under it, ask an agent for one, fold its branches), then its children to the
//! right, joined by a line. Other shapes draw the plain card.

use crate::ui::components::NamedButton;
use super::board::{BoardView, PieceView};
use super::{labels, send, FrameEvent};
use crate::domain::frames::tree::{can_grow, child_key, children, under, TreePiece, MAX_DEPTH};
use crate::domain::frames::{Place, Shape};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

impl TreePiece for PieceView {
    fn tree_id(&self) -> &PostId {
        &self.id
    }
    fn tree_place(&self) -> &Place {
        &self.place
    }
}

/// `piece` as a slot shows it: with its branches on a tree board, the plain card elsewhere.
pub fn piece_node(piece: &PieceView, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    match board.tool.shape() {
        Shape::Tree => node(piece, board, theme, 0),
        _ => super::piece::piece_card(piece, board, theme).into_any_element(),
    }
}

/// Write under it, ask an agent for one, and fold or unfold its `kids` branches.
fn controls(piece: &PieceView, kids: usize, open: bool, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let grows = can_grow(board.tool, &board.pieces, &piece.place);
    let name = child_key(board.tool).map(|key| labels::region_name(board.tool, key)).unwrap_or_default();
    let (add_tip, ask_tip) = (rust_i18n::t!("frames.tree.add_under", name = name.clone()).to_string(), rust_i18n::t!("frames.tree.ask_under", name = name).to_string());
    let add = grows.then(|| Button::new(dev_ids::item(dev_ids::FRAME_NODE_ADD, piece.id.as_str())).ghost().small().icon(Icon::new(LucideIcon::Plus)).named(add_tip).on_click(send(&board.on_event, FrameEvent::WriteIn(under(piece.id.clone())))));
    let ask_event = FrameEvent::AskAgents { frame: board.frame.clone(), place: Some(under(piece.id.clone())) };
    let ask = grows.then(|| Button::new(dev_ids::item(dev_ids::FRAME_NODE_ASK, piece.id.as_str())).ghost().small().icon(Icon::new(LucideIcon::Sparkles)).named(ask_tip).disabled(!board.can_ask).on_click(send(&board.on_event, ask_event)));
    let fold = (kids > 0).then(|| {
        let (icon, key) = if open { (LucideIcon::ChevronDown, "frames.tree.fold") } else { (LucideIcon::ChevronRight, "frames.tree.unfold") };
        let button = Button::new(dev_ids::item(dev_ids::FRAME_NODE_FOLD, piece.id.as_str())).ghost().small().icon(Icon::new(icon)).named(tr(key));
        let button = if open { button } else { button.label(kids.to_string()) };
        button.on_click(send(&board.on_event, FrameEvent::Toggle(piece.id.clone())))
    });
    div().flex().items_center().gap(theme.inline_gap).children(add).children(ask).children(fold)
}

/// The children of a piece, each a node, and the field writing a new one, behind a line.
fn branches(kids: Vec<&PieceView>, piece: &PieceView, board: &BoardView<'_>, theme: &ThemeTokens, level: usize) -> Div {
    let field = board.writing_at(&under(piece.id.clone())).map(|input| div().w(theme.frame_gallery_card_width).child(super::slot::field(input, board, theme)));
    div()
        .flex()
        .flex_col()
        .gap(theme.spacing_xs)
        .pl(theme.spacing_sm)
        .border_l(theme.border_width_threadline)
        .border_color(theme.border_strong)
        .children(kids.into_iter().map(|kid| node(kid, board, theme, level + 1)))
        .children(field)
}

/// The children of `piece` the board draws when it sits at `level` (none once folded, or
/// past [`MAX_DEPTH`]), and how many it has.
pub fn shown_children<'b>(piece: &PieceView, board: &'b BoardView<'_>, level: usize) -> (Vec<&'b PieceView>, usize) {
    let all: Vec<&PieceView> = if level < MAX_DEPTH { children(&board.pieces, &piece.id).collect() } else { Vec::new() };
    let count = all.len();
    let shown = if board.collapsed.contains(&piece.id) { Vec::new() } else { all };
    (shown, count)
}

/// `piece`, its controls, and (unless folded) its branches to the right.
fn node(piece: &PieceView, board: &BoardView<'_>, theme: &ThemeTokens, level: usize) -> AnyElement {
    let (kids, count) = shown_children(piece, board, level);
    let open = !board.collapsed.contains(&piece.id);
    let writing = board.writing_at(&under(piece.id.clone())).is_some();
    let card = div().w(theme.frame_gallery_card_width).flex_none().flex().flex_col().gap(theme.spacing_3xs).child(super::piece::piece_card(piece, board, theme)).child(controls(piece, count, open, board, theme));
    let branches = (!kids.is_empty() || writing).then(|| branches(kids, piece, board, theme, level));
    div().flex().items_start().gap(theme.spacing_sm).child(card).children(branches).into_any_element()
}
