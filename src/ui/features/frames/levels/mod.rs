//! The levels boards (ladder of inference, abstraction ladder, iceberg, Minto pyramid and
//! second-order thinking), drawn across the board's width rather than as one tall column:
//! ladder rungs step sideways as they climb, the Minto pyramid widens downward, the iceberg
//! widens under a waterline, and consequence orders spread out from left to right. A line
//! over the board says which way the levels are worked (or how to start, while it is empty).

use super::board::BoardView;
use super::shape::ShapeRenderer;
use crate::domain::frames::{regions, Region, ToolKey};
use crate::theme::ThemeTokens;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

/// The Levels renderer.
pub struct Levels;

/// How a levels tool is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// Rungs stepping sideways, the top rung furthest right.
    Stairs,
    /// Levels widening downward, centred.
    Pyramid,
    /// A pyramid whose levels below the first sit under a waterline.
    Iceberg,
    /// Levels side by side, each wider than the one before.
    Spread,
}

/// Where one level sits: how far in from the left it starts and its share of the width (for
/// [`Look::Spread`], its share of the row).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub inset: f32,
    pub width: f32,
}

/// The share of the width a stair rung takes.
const STAIR_WIDTH: f32 = 0.6;
/// The share of the width the narrowest level of a pyramid or iceberg takes.
const NARROWEST: f32 = 0.4;
/// The levels of an iceberg above its waterline.
const ABOVE_WATER: usize = 1;

/// How `tool` is drawn.
pub fn look(tool: ToolKey) -> Look {
    match tool {
        ToolKey::LadderOfInference | ToolKey::AbstractionLadder => Look::Stairs,
        ToolKey::MintoPyramid => Look::Pyramid,
        ToolKey::Iceberg => Look::Iceberg,
        _ => Look::Spread,
    }
}

/// The bands of `count` levels drawn as `look`, top (or left) level first.
pub fn bands(look: Look, count: usize) -> Vec<Band> {
    let last = count.saturating_sub(1).max(1) as f32;
    (0..count)
        .map(|at| {
            let step = at as f32 / last;
            match look {
                Look::Stairs => Band { inset: (1.0 - STAIR_WIDTH) * (1.0 - step), width: STAIR_WIDTH },
                Look::Pyramid | Look::Iceberg => {
                    let width = NARROWEST + (1.0 - NARROWEST) * step;
                    Band { inset: (1.0 - width) / 2.0, width }
                }
                Look::Spread => Band { inset: 0.0, width: (at + 2) as f32 / (2..count + 2).sum::<usize>() as f32 },
            }
        })
        .collect()
}

fn caption(board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let words = if board.pieces.is_empty() { "empty" } else { "flow" };
    let icon = match look(board.tool) {
        Look::Spread => LucideIcon::ArrowRight,
        _ if board.tool == ToolKey::AbstractionLadder => LucideIcon::ArrowUpDown,
        _ => LucideIcon::ArrowDown,
    };
    let text = tr(&format!("frames.tool.{}.{words}", board.tool.key()));
    div().flex().items_center().gap(theme.inline_gap).text_size(theme.font_size_xs).text_color(theme.text_muted).child(Icon::new(icon).size(theme.icon_size_sm).text_color(theme.text_muted)).child(text)
}

/// One level, placed in its band of a stacked board.
fn row(region: &Region, band: Band, board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    div().w_full().flex().child(div().ml(relative(band.inset)).w(relative(band.width)).child(super::slot::render_slot(region, board, theme)))
}

fn waterline(theme: &ThemeTokens) -> Div {
    let line = div().flex_1().border_t(theme.border_width_hairline).border_color(theme.tint_sky_border);
    let label = div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(tr("frames.tool.iceberg.waterline"));
    div().w_full().flex().items_center().gap(theme.control_gap).child(line).child(label)
}

/// Rows top to bottom; an iceberg's lower rows sit in the water, under its waterline.
fn stacked(board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let all = regions(board.tool);
    let look = look(board.tool);
    let mut rows: Vec<Div> = all.iter().zip(bands(look, all.len())).map(|(region, band)| row(region, band, board, theme)).collect();
    let column = |rows: Vec<Div>| div().w_full().flex().flex_col().gap(theme.spacing_sm).children(rows);
    if look != Look::Iceberg || rows.len() <= ABOVE_WATER {
        return column(rows);
    }
    let below = rows.split_off(ABOVE_WATER);
    let water = column(below).p(theme.spacing_sm).rounded(theme.radius_md).bg(theme.tint_sky_bg);
    column(rows).child(waterline(theme)).child(water)
}

/// Columns left to right, each wider than the last, an arrow between each.
fn spread(board: &BoardView<'_>, theme: &ThemeTokens) -> Div {
    let all = regions(board.tool);
    let mut items: Vec<AnyElement> = Vec::new();
    for (at, (region, band)) in all.iter().zip(bands(Look::Spread, all.len())).enumerate() {
        if at > 0 {
            items.push(div().flex_none().pt(theme.spacing_lg).child(Icon::new(LucideIcon::ChevronRight).size(theme.icon_size_sm).text_color(theme.text_muted)).into_any_element());
        }
        items.push(div().flex_basis(relative(band.width)).flex_grow(band.width).min_w_0().child(super::slot::render_slot(region, board, theme)).into_any_element());
    }
    div().w_full().flex().items_start().gap(theme.spacing_xs).children(items)
}

impl ShapeRenderer for Levels {
    fn render(&self, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
        let body = if look(board.tool) == Look::Spread { spread(board, theme) } else { stacked(board, theme) };
        div().w_full().flex().flex_col().gap(theme.spacing_sm).child(caption(board, theme)).child(body).into_any_element()
    }
}

#[cfg(test)]
mod tests;
