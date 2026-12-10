//! The Zwicky box on a table board: the parts of the problem as columns, each with its values
//! stacked under it and "Add a value" at the foot, then "Add a part". Picking one value per
//! column builds a combination, shown under the box with "Save as a post".

use crate::ui::components::NamedButton;
use super::board::{BoardView, PieceView};
use super::table::{cell_box, cell_foot, kind_heading, written_or_foot};
use super::{send, FrameEvent};
use crate::domain::frames::table::next_row_in;
use crate::domain::frames::zwicky::picks;
use crate::domain::frames::{combination, combination_text, Place, TableEdit, TableSize};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use std::collections::BTreeMap;

/// The values of column `col`, top to bottom.
fn values<'a>(col: u8, board: &'a BoardView<'_>) -> Vec<&'a PieceView> {
    let mut values: Vec<&PieceView> = board.pieces.iter().filter(|piece| matches!(piece.place, Place::Cell { row: 1.., col: at } if at == col)).collect();
    values.sort_by_key(|piece| super::table::cell_of(&piece.place).0);
    values
}

/// One value: its pick button (on when picked) beside its card.
fn value(col: u8, piece: &PieceView, picked: bool, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    let edit = TableEdit::Pick { col, piece: (!picked).then(|| piece.id.clone()) };
    let pick = Button::new(dev_ids::item(dev_ids::FRAME_PICK, piece.id.as_str())).small().icon(Icon::new(LucideIcon::CircleCheck)).named(tr("frames.table.pick")).on_click(send(&board.on_event, FrameEvent::Table { frame: board.frame.clone(), edit }));
    let pick = if picked { pick.primary() } else { pick.ghost() };
    let (background, border) = if picked { (theme.accent_brand_subtle, theme.accent_brand_border) } else { (theme.bg_transparent, theme.bg_transparent) };
    let card = div().flex_1().min_w_0().child(super::piece::piece_card(piece, board, theme));
    div().flex().items_start().gap(theme.spacing_3xs).p(theme.spacing_3xs).rounded(theme.radius_md).bg(background).border(theme.border_width_hairline).border_color(border).child(pick).child(card).into_any_element()
}

/// One part: its head, its values, then "Add a value".
fn column(col: u8, picked: &BTreeMap<u8, PostId>, places: &[Place], board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
    let head = Place::Cell { row: 0, col };
    let mut children = written_or_foot(&head, "frames.tool.zwicky_box.add_part", board, theme);
    children.extend(values(col, board).into_iter().map(|piece| value(col, piece, picked.get(&col) == Some(&piece.id), board, theme)));
    let next = Place::Cell { row: next_row_in(col, places), col };
    children.push(cell_foot(&next, "frames.tool.zwicky_box.add_value", board, theme));
    cell_box(&head, theme.frame_table_cell_width, None, children, theme).into_any_element()
}

/// The combination picked so far and "Save as a post".
fn combination_bar(board: &BoardView<'_>, theme: &ThemeTokens) -> impl IntoElement {
    let pieces: Vec<(&PostId, &Place, &str)> = board.pieces.iter().map(|piece| (&piece.id, &piece.place, piece.text.as_str())).collect();
    let choices = combination(board.spec, &pieces);
    let title = div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(tr("frames.tool.zwicky_box.combination"));
    let text = combination_text(&choices).and_then(|text| text.lines().next().map(str::to_string));
    let line = match text.clone() {
        Some(text) => div().text_size(theme.font_size_md).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(text),
        None => div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(tr("frames.tool.zwicky_box.pick_hint")),
    };
    let save = Button::new(dev_ids::FRAME_COMBINATION_SAVE).primary().small().icon(Icon::new(LucideIcon::Save)).label(tr("frames.tool.zwicky_box.save")).disabled(text.is_none()).on_click(send(&board.on_event, FrameEvent::SaveCombination(board.frame.clone())));
    let words = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(title).child(line);
    div().dev_id(dev_ids::FRAME_COMBINATION).p(theme.card_padding).rounded(theme.radius_md).bg(theme.bg_callout).border(theme.border_width_hairline).border_color(theme.border_subtle).flex().items_center().gap(theme.control_gap).child(words).child(save)
}

/// The whole box: the parts heading, the columns, "Add a part", then the combination.
pub fn render(board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let places: Vec<Place> = board.pieces.iter().map(|piece| piece.place.clone()).collect();
    let size = TableSize::of(&places);
    let picked = picks(board.spec);
    let columns = (1..=size.cols).map(|col| column(col, &picked, &places, board, theme));
    let next = Place::Cell { row: 0, col: size.next_col() };
    let add = cell_box(&next, theme.frame_table_cell_width, None, vec![cell_foot(&next, "frames.tool.zwicky_box.add_part", board, theme)], theme).into_any_element();
    let heading = div().flex().gap(theme.control_gap).child(kind_heading("parameter", board, theme)).child(kind_heading("value", board, theme));
    let grid = div().flex().items_start().gap(theme.spacing_2xs).children(columns).child(add);
    div().flex().flex_col().gap(theme.spacing_sm).child(heading).child(grid).child(combination_bar(board, theme))
}
