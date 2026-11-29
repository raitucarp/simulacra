//! Tinted surfaces: the band behind a page header and the backdrop of an illustration.

use crate::theme::{Gradient, ThemeTokens};
use crate::ui::illustration::Illustration;
use crate::ui::motion::{scale_in, Speed};
use gpui_kit::*;

const ART_ID: &str = "backdrop-art";

/// The band a page's title row sits in.
pub fn hero_band(theme: &ThemeTokens) -> Div {
    div()
        .w_full()
        .px(theme.panel_padding)
        .py(theme.card_padding)
        .rounded(theme.radius_lg)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .bg(theme.gradient(Gradient::Hero))
}

/// `art` on a tinted, rounded backdrop, growing into place.
pub fn art_backdrop(art: Illustration, theme: &ThemeTokens) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .px(theme.section_gap)
        .py(theme.spacing_sm)
        .rounded(theme.radius_xl)
        .bg(theme.gradient(Gradient::Backdrop))
        .child(scale_in(ART_ID, art, Speed::Slow))
}
