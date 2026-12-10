//! The table shape (decision matrix, Zwicky box): a header row of column heads, rows under it,
//! and a last row or column whose "Add …" writes the head of a new one, so a table grows as
//! it is written. Each cell lists its pieces (cards with their own menus) and, where it is
//! empty or new, a field to write in and an "Ask an agent" button. The decision matrix is
//! drawn by [`super::matrix_view`], the Zwicky box by [`super::zwicky_view`].

use crate::ui::components::NamedButton;
use super::board::BoardView;
use super::shape::ShapeRenderer;
use super::{labels, send, FrameEvent};
use crate::domain::frames::{Place, ToolKey};
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

/// The Table renderer.
pub struct Table;

impl ShapeRenderer for Table {
    fn render(&self, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
        let (body, how) = match board.tool {
            ToolKey::ZwickyBox => (super::zwicky_view::render(board, theme), "frames.tool.zwicky_box.how"),
            _ => (super::matrix_view::render(board, theme), "frames.tool.decision_matrix.how"),
        };
        let how = div().text_size(theme.font_size_xs).line_height(relative(theme.line_height_body)).text_color(theme.text_muted).child(tr(how));
        let table = div().dev_id(dev_ids::FRAME_TABLE).w_full().overflow_x_scroll().pb(theme.spacing_xs).child(body);
        div().w_full().flex().flex_col().gap(theme.spacing_sm).child(how).child(table).into_any_element()
    }
}

/// The row and column of `place` (0, 0 for a place that is no cell).
pub fn cell_of(place: &Place) -> (u8, u8) {
    match place {
        Place::Cell { row, col } => (*row, *col),
        _ => (0, 0),
    }
}

/// The id `<prefix>:<row>-<col>` of a cell's element.
pub fn cell_id(prefix: &str, place: &Place) -> ElementId {
    let (row, col) = cell_of(place);
    dev_ids::item(prefix, &format!("{row}-{col}"))
}

/// A cell `width` wide holding `children`, on the card surface or `fill` (a winner, a pick).
pub fn cell_box(place: &Place, width: Pixels, fill: Option<(Rgba, Rgba)>, children: Vec<AnyElement>, theme: &ThemeTokens) -> impl IntoElement {
    let (background, border) = fill.unwrap_or((theme.bg_card, theme.border_subtle));
    div()
        .dev_id(cell_id(dev_ids::FRAME_CELL, place))
        .w(width)
        .flex_none()
        .min_h(theme.frame_table_cell_min_height)
        .p(theme.spacing_xs)
        .rounded(theme.radius_md)
        .bg(background)
        .border(theme.border_width_hairline)
        .border_color(border)
        .flex()
        .flex_col()
        .gap(theme.spacing_xs)
        .children(children)
}

/// The cards of the pieces at `place`, in board order.
pub fn pieces_at(place: &Place, board: &BoardView<'_>, theme: &ThemeTokens) -> Vec<AnyElement> {
    board.at(place).map(|piece| super::piece::piece_card(piece, board, theme).into_any_element()).collect()
}

/// The foot of a cell: its field while it is written in, else a "write" button labelled with
/// the locale key `label` and "Ask an agent".
pub fn cell_foot(place: &Place, label: &str, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    if let Some(input) = board.writing_at(place) {
        return super::slot::field(input, board, theme).into_any_element();
    }
    let write = Button::new(cell_id(dev_ids::FRAME_CELL_WRITE, place)).ghost().xsmall().icon(Icon::new(LucideIcon::Plus)).label(tr(label)).on_click(send(&board.on_event, FrameEvent::WriteIn(place.clone())));
    let event = FrameEvent::AskAgents { frame: board.frame.clone(), place: Some(place.clone()) };
    let ask = Button::new(cell_id(dev_ids::FRAME_CELL_ASK, place)).ghost().small().icon(Icon::new(LucideIcon::Sparkles)).named(tr("frames.board.ask_slot")).disabled(!board.can_ask).on_click(send(&board.on_event, event));
    div().flex().flex_wrap().items_center().gap(theme.inline_gap).child(write).child(ask).into_any_element()
}

/// A cell's pieces, then its foot when it has none (a head or value still to write).
pub fn written_or_foot(place: &Place, label: &str, board: &BoardView<'_>, theme: &ThemeTokens) -> Vec<AnyElement> {
    let mut children = pieces_at(place, board, theme);
    if children.is_empty() || board.writing_at(place).is_some() {
        children.push(cell_foot(place, label, board, theme));
    }
    children
}

/// The heading of a kind of cell (`region`: option, criterion, part): its small picture, name
/// and hint.
pub fn kind_heading(region: &str, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    let place = crate::domain::frames::regions(board.tool).iter().find(|r| r.key == region).map(|r| r.place.clone()).unwrap_or_default();
    let picture = div().flex_none().child(super::art::place_picture(board.tool, &place, theme.frame_slot_art_width));
    let name = div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(labels::region_name(board.tool, region));
    let hint = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(labels::region_hint(board.tool, region));
    div().flex().items_center().gap(theme.inline_gap).child(picture).child(div().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(name).child(hint)).into_any_element()
}

/// A "−  n  +" stepper of 1–5: `down` and `up` send their events, each off at its end.
pub fn stepper(ids: (ElementId, ElementId), value: Option<u8>, events: (FrameEvent, FrameEvent), board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let top = crate::domain::frames::matrix::TOP;
    let down = Button::new(ids.0).ghost().small().icon(Icon::new(LucideIcon::Minus)).named(rust_i18n::t!("a11y.decrease").to_string()).disabled(value.is_none_or(|value| value <= 1)).on_click(send(&board.on_event, events.0));
    let up = Button::new(ids.1).ghost().small().icon(Icon::new(LucideIcon::Plus)).named(rust_i18n::t!("a11y.increase").to_string()).disabled(value.is_some_and(|value| value >= top)).on_click(send(&board.on_event, events.1));
    let shown = value.map_or_else(|| tr("frames.table.unscored"), |value| value.to_string());
    let number = div().w(theme.frame_score_width).flex().justify_center().text_size(theme.font_size_lg).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(shown);
    div().flex().items_center().gap(theme.spacing_3xs).child(down).child(number).child(up)
}
