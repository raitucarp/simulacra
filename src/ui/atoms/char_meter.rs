//! Atomic character counter meter with threshold color changes.

use crate::domain::MAX_POST_CHARS;
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

/// Remaining-character margin at which the meter switches to the warning color.
const CHAR_WARNING_MARGIN: usize = 20;

/// Renders a character meter indicator (e.g. `120 / 280`).
pub fn render_char_meter(current: usize, theme: &ThemeTokens) -> impl IntoElement {
    render_char_meter_of(current, MAX_POST_CHARS, theme)
}

/// Renders a character meter against a per-post limit of `max` (the Post length
/// setting). Near the limit it turns amber behind a warning icon, past it red
/// behind a stop icon, so the state never rests on colour alone (U-36).
pub fn render_char_meter_of(current: usize, max: usize, theme: &ThemeTokens) -> impl IntoElement {
    let (color, icon) = if current > max {
        (theme.accent_danger_text, Some(LucideIcon::CircleX))
    } else if current >= max.saturating_sub(CHAR_WARNING_MARGIN) {
        (theme.warning_text, Some(LucideIcon::CircleAlert))
    } else {
        (theme.text_muted, None)
    };

    div()
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .text_size(theme.font_size_label)
        .text_color(color)
        .children(icon.map(|icon| Icon::new(icon).size(theme.icon_size_xs)))
        .child(t!("composer.char_counter", count = current, max = max).to_string())
}
