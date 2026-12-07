//! One lane per point of view, side by side (six hats; later the two sides of a conflict),
//! wrapping onto a second line on a narrow board. Each lane is a slot drawn by
//! [`super::slot::render_slot`] on its hat's colour, a tint of the theme: white the plain
//! raised surface, red rose, black slate, yellow amber, green mint, blue sky. A lane that is no
//! hat keeps the card surface.

use super::board::BoardView;
use super::shape::ShapeRenderer;
use crate::domain::frames::{regions, Region, ToolKey};
use crate::domain::post::Tint;
use crate::theme::{tint_colors, ThemeTokens, TintColors};
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use gpui_kit::*;

/// The Perspectives renderer.
pub struct Perspectives;

/// The colours of the lane `key` of a `tool` board: its hat's tint, or the card surface.
pub fn lane_colors(tool: ToolKey, key: &str, theme: &ThemeTokens) -> TintColors {
    let tint = match (tool, key) {
        (ToolKey::SixHats, "red") => Some(Tint::Rose),
        (ToolKey::SixHats, "black") => Some(Tint::Slate),
        (ToolKey::SixHats, "yellow") => Some(Tint::Amber),
        (ToolKey::SixHats, "green") => Some(Tint::Mint),
        (ToolKey::SixHats, "blue") => Some(Tint::Sky),
        (ToolKey::SixHats, "white") => return TintColors { background: theme.bg_elevated, border: theme.border_strong },
        _ => None,
    };
    tint.map_or(TintColors { background: theme.bg_card, border: theme.border_subtle }, |tint| tint_colors(tint, theme))
}

fn lane(region: &Region, board: &BoardView<'_>, theme: &ThemeTokens) -> impl IntoElement {
    let colors = lane_colors(board.tool, region.key, theme);
    div()
        .dev_id(dev_ids::item(dev_ids::FRAME_LANE, region.key))
        .flex_1()
        .min_w(theme.frame_lane_min_width)
        .p(theme.spacing_2xs)
        .rounded(theme.radius_lg)
        .bg(colors.background)
        .border(theme.border_width_threadline)
        .border_color(colors.border)
        .child(super::slot::render_slot(region, board, theme))
}

impl ShapeRenderer for Perspectives {
    fn render(&self, board: &BoardView<'_>, theme: &ThemeTokens) -> AnyElement {
        let lanes = regions(board.tool).iter().map(|region| lane(region, board, theme));
        div().w_full().flex().flex_wrap().items_stretch().gap(theme.spacing_sm).children(lanes).into_any_element()
    }
}
