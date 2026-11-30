//! Tables: each row laid out on its own with the shares its table worked out, or, on a narrow
//! screen, a table of many columns as cards naming each cell.

use super::ctx::BlockCtx;
use super::text::rich_text;
use crate::docs::Table;
use crate::theme::ThemeTokens;
use crate::ui::features::docs::table_rows::{table_rows, TableRow};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

/// Columns from which a narrow screen lists a table cell by cell.
const STACKED_COLUMNS: usize = 4;

/// One row.
pub(super) fn table_row(row: &TableRow, ctx: &BlockCtx<'_>) -> Div {
    match ctx.compact && row.header.len() >= STACKED_COLUMNS {
        true => stacked(row, ctx),
        false => columns(row, ctx),
    }
}

/// A whole table (inside another block).
pub(super) fn whole(table: &Table, ctx: &BlockCtx<'_>) -> Div {
    div().w_full().flex().flex_col().children(table_rows(table).iter().map(|row| table_row(row, ctx)))
}

/// The edges a row adds to its table's outline.
fn outlined(row: &TableRow, base: Div, theme: &ThemeTokens) -> Div {
    base.w_full()
        .border_l(theme.border_width_hairline)
        .border_r(theme.border_width_hairline)
        .border_b(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .when(row.first, |base| base.border_t(theme.border_width_hairline).rounded_t(theme.radius_sm))
        .when(row.head, |base| base.bg(theme.bg_card))
        .when(row.last, |base| base.rounded_b(theme.radius_sm))
}

fn text_of(row: &TableRow, theme: &ThemeTokens) -> Div {
    let color = if row.head { theme.text_muted } else { theme.text_secondary };
    div().font_family(theme.font_family_body.clone()).line_height(relative(theme.line_height_body)).text_color(color).when(row.head, |text| text.font_weight(FontWeight::SEMIBOLD))
}

fn columns(row: &TableRow, ctx: &BlockCtx<'_>) -> Div {
    let theme = ctx.theme;
    let size = if row.head { theme.font_size_xs } else { theme.font_size_sm };
    let cells = row.cells.iter().zip(row.shares.iter()).enumerate().map(|(at, (cell, share))| {
        text_of(row, theme)
            .w(relative(*share))
            .min_w_0()
            .px(theme.spacing_sm_plus)
            .py(theme.spacing_xs_plus)
            .when(at > 0, |cell| cell.border_l(theme.border_width_hairline).border_color(theme.border_subtle))
            .child(rich_text(cell, size, ctx))
    });
    outlined(row, div().flex(), theme).children(cells)
}

/// The row's cells one under another, each under its column's name.
fn stacked(row: &TableRow, ctx: &BlockCtx<'_>) -> Div {
    let theme = ctx.theme;
    if row.head {
        return div();
    }
    let cells = row.cells.iter().zip(row.header.iter()).filter(|(cell, _)| !cell.is_empty()).map(|(cell, name)| {
        let name = div().text_color(theme.text_muted).child(rich_text(name, theme.font_size_2xs, ctx));
        div().flex().flex_col().child(name).child(text_of(row, theme).child(rich_text(cell, theme.font_size_sm, ctx)))
    });
    div().w_full().p(theme.spacing_sm).mb(theme.spacing_xs).rounded(theme.radius_sm).border(theme.border_width_hairline).border_color(theme.border_subtle).bg(theme.bg_card).flex().flex_col().gap(theme.spacing_xs).children(cells)
}
