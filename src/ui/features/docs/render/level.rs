//! The mark of a page's level.

use crate::docs::Level;
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

const fn icon(level: Level) -> LucideIcon {
    match level {
        Level::Beginner => LucideIcon::Sprout,
        Level::Comfortable => LucideIcon::Flower2,
        Level::Expert => LucideIcon::TreePine,
    }
}

/// Who a page is written for: Beginner, Comfortable or Expert.
pub(super) fn level_badge(level: Level, theme: &ThemeTokens) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(theme.spacing_2xs)
        .px(theme.spacing_xs)
        .rounded(theme.radius_full)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .bg(theme.bg_elevated)
        .text_size(theme.font_size_xs)
        .text_color(theme.text_muted)
        .child(Icon::new(icon(level)).size(theme.icon_size_xs))
        .child(t!(level.title_key()).to_string())
}
