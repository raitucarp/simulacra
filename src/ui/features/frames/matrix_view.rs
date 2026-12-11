//! The decision matrix on a table board: options down the first column, criteria across the
//! header with their weights (1–5), a score (1–5) where each option meets each criterion with
//! its reasons under it, and each option's weighted total at the end of its row, the best
//! one (or the tied best) marked. Writing a head in the last row or column adds an option or a
//! criterion.

use super::board::BoardView;
use super::table::{cell_box, cell_foot, kind_heading, pieces_at, stepper, written_or_foot};
use super::FrameEvent;
use crate::domain::frames::{Matrix, Place, TableEdit};
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

fn edit(board: &BoardView<'_>, edit: TableEdit) -> FrameEvent {
    FrameEvent::Table { frame: board.frame.clone(), edit }
}

fn small(text: String, theme: &ThemeTokens) -> Div {
    div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(text)
}

/// A criterion's head: its pieces (or the field to write it) and its weight.
fn criterion(col: u8, matrix: &Matrix, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    let place = Place::Cell { row: 0, col };
    let mut children = written_or_foot(&place, "frames.tool.decision_matrix.add_criterion", board, theme);
    let weight = matrix.weight(col);
    let ids = (dev_ids::item(dev_ids::FRAME_WEIGHT_DOWN, &col.to_string()), dev_ids::item(dev_ids::FRAME_WEIGHT_UP, &col.to_string()));
    let events = (edit(board, TableEdit::Weight { col, weight: weight.saturating_sub(1) }), edit(board, TableEdit::Weight { col, weight: weight + 1 }));
    let line = div().flex().items_center().justify_between().gap(theme.inline_gap).child(small(tr("frames.table.weight"), theme)).child(stepper(ids, Some(weight), events, board, theme));
    children.push(div().flex().flex_col().gap(theme.spacing_3xs).child(line).child(small(tr("frames.table.weight_hint"), theme)).into_any_element());
    cell_box(&place, theme.frame_table_cell_width, None, children, theme).into_any_element()
}

/// The score of `row` on `col`: the number with its stepper, then its reasons.
fn score(row: u8, col: u8, matrix: &Matrix, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    let place = Place::Cell { row, col };
    let value = matrix.score(row, col);
    let ids = (super::table::cell_id(dev_ids::FRAME_SCORE_DOWN, &place), super::table::cell_id(dev_ids::FRAME_SCORE_UP, &place));
    let down = value.map(|value| value.saturating_sub(1).max(1));
    let events = (edit(board, TableEdit::Score { row, col, score: down }), edit(board, TableEdit::Score { row, col, score: Some(value.map_or(1, |value| value + 1)) }));
    let readout = div().flex().items_center().justify_between().gap(theme.inline_gap).child(small(tr("frames.table.score_hint"), theme)).child(stepper(ids, value, events, board, theme));
    let mut children = vec![readout.into_any_element()];
    children.extend(pieces_at(&place, board, theme));
    if board.at(&place).next().is_none() || board.writing_at(&place).is_some() {
        children.push(cell_foot(&place, "frames.table.reason", board, theme));
    }
    cell_box(&place, theme.frame_table_cell_width, None, children, theme).into_any_element()
}

/// The total of `row`, with a trophy on the best.
fn total(row: u8, matrix: &Matrix, theme: &ThemeTokens) -> AnyElement {
    let wins = matrix.wins(row);
    let number = div().text_size(theme.font_size_xl).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(matrix.total(row).to_string());
    let best = wins.then(|| div().flex().items_center().gap(theme.spacing_3xs).text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.accent_success_text).child(Icon::new(LucideIcon::Trophy).size(theme.icon_size_sm)).child(tr("frames.table.best")));
    let (background, border) = if wins { (theme.accent_success_subtle, theme.accent_success_border) } else { (theme.bg_callout, theme.border_subtle) };
    let cell = div().dev_id(dev_ids::item(dev_ids::FRAME_TOTAL, &row.to_string())).w(theme.frame_table_total_width).flex_none().p(theme.spacing_xs).rounded(theme.radius_md).bg(background).border(theme.border_width_hairline).border_color(border);
    cell.flex().flex_col().justify_center().gap(theme.spacing_3xs).child(number).children(best).into_any_element()
}

fn row_of(cells: impl IntoIterator<Item = AnyElement>, theme: &ThemeTokens) -> Div {
    div().flex().items_stretch().gap(theme.spacing_2xs).children(cells)
}

/// The header: the options' heading, each criterion, "Add a criterion" and the total's heading.
fn header(matrix: &Matrix, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let corner = div().w(theme.frame_table_head_width).flex_none().flex().flex_col().justify_end().gap(theme.spacing_xs).child(kind_heading("option", board, theme)).child(kind_heading("criterion", board, theme));
    let criteria = (1..=matrix.size.cols).map(|col| criterion(col, matrix, board, theme));
    let next = Place::Cell { row: 0, col: matrix.size.next_col() };
    let add = cell_box(&next, theme.frame_table_cell_width, None, vec![cell_foot(&next, "frames.tool.decision_matrix.add_criterion", board, theme)], theme).into_any_element();
    let heading = div().w(theme.frame_table_total_width).flex_none().flex().items_end().child(small(tr("frames.table.total"), theme));
    row_of(std::iter::once(corner.into_any_element()).chain(criteria).chain([add, heading.into_any_element()]), theme)
}

/// One option's row: its head, its scores, a gap under "Add a criterion" and its total.
fn option_row(row: u8, matrix: &Matrix, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let place = Place::Cell { row, col: 0 };
    let fill = matrix.wins(row).then_some((theme.accent_success_subtle, theme.accent_success_border));
    let head = cell_box(&place, theme.frame_table_head_width, fill, written_or_foot(&place, "frames.tool.decision_matrix.add_option", board, theme), theme).into_any_element();
    let scores = (1..=matrix.size.cols).map(|col| score(row, col, matrix, board, theme));
    let gap = div().w(theme.frame_table_cell_width).flex_none().into_any_element();
    row_of(std::iter::once(head).chain(scores).chain([gap, total(row, matrix, theme)]), theme)
}

/// The whole matrix, ending with "Add an option".
pub fn render(board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let matrix = Matrix::read(board.spec, board.pieces.iter().map(|piece| (&piece.place, piece.text.as_str())));
    let rows = (1..=matrix.size.rows).map(|row| option_row(row, &matrix, board, theme));
    let next = Place::Cell { row: matrix.size.next_row(), col: 0 };
    let add = cell_box(&next, theme.frame_table_head_width, None, vec![cell_foot(&next, "frames.tool.decision_matrix.add_option", board, theme)], theme);
    div().flex().flex_col().gap(theme.spacing_2xs).child(header(&matrix, board, theme)).children(rows).child(div().flex().child(add))
}
