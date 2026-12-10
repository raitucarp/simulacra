//! The developer API badge (`DEV API · :47613`), shown while the server runs (WS1).

use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use gpui_kit::{div, FontWeight, IntoElement, ParentElement, Styled};

/// A small accent pill with the badge text.
pub(super) fn render_dev_badge(text: String, theme: &ThemeTokens) -> impl IntoElement {
    div()
        .dev_id(dev_ids::TITLE_BAR_DEV_API_BADGE)
        .flex_none()
        .mr(theme.spacing_sm)
        .px(theme.spacing_sm)
        .py(theme.spacing_2xs)
        .rounded(theme.radius_full)
        .border(theme.border_width_hairline)
        .border_color(theme.accent_brand)
        .text_size(theme.font_size_2xs)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.accent_brand_text)
        .child(text)
}
