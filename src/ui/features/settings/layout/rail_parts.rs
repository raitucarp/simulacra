//! Pieces of the category rail: the search box, a button's label, the open category's accent
//! bar, the match-count and unsaved badges and the privacy footer.

use super::super::props::SettingsInputs;
use super::super::tabs::SettingsTab;
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::input::Input;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

/// The settings search box.
pub(in crate::ui::features::settings) fn search_box(theme: &ThemeTokens, inputs: &SettingsInputs) -> Input {
    Input::new(&inputs.search).cleanable(true).prefix(Icon::new(LucideIcon::Search).size(theme.icon_size_sm)).text_size(theme.font_size_label)
}

/// The category name of a full-width button.
pub(super) fn tab_label(theme: &ThemeTokens, tab: SettingsTab, active: bool) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_size(theme.font_size_sm)
        .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
        .text_color(if active { theme.text_primary } else { theme.text_secondary })
        .child(tab.title())
}

/// The accent bar on the open category's leading edge: the open state shows by shape, not by a
/// faint fill alone (U-36).
pub(super) fn active_bar(theme: &ThemeTokens) -> Div {
    let bar = div().w(theme.nav_active_bar_width).h(theme.nav_active_bar_height).rounded(theme.radius_full).bg(theme.border_selected);
    div().absolute().left_0().top_0().bottom_0().flex().items_center().child(bar)
}

/// Unsaved AI changes: an "Unsaved" badge in words (U-32), or a dot where a compact rail
/// has no room for them.
pub(super) fn unsaved_mark(theme: &ThemeTokens, compact: bool) -> Div {
    if compact {
        return div().size(theme.dot_size_sm).rounded(theme.radius_full).bg(theme.warning);
    }
    div()
        .flex_none()
        .px(theme.spacing_xs)
        .rounded(theme.radius_full)
        .border(theme.border_width_hairline)
        .border_color(theme.accent_dialectic_border)
        .text_size(theme.font_size_2xs)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.warning_text)
        .child(t!("settings.rail_unsaved").to_string())
}

/// Matches in a category while searching.
pub(super) fn count_badge(theme: &ThemeTokens, count: usize) -> Div {
    div()
        .px(theme.spacing_xs)
        .rounded(theme.radius_full)
        .bg(theme.accent_dialectic_subtle)
        .text_size(theme.font_size_2xs)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.accent_dialectic_text)
        .child(count.to_string())
}

/// "Everything stays on this computer."
pub(super) fn render_footer(theme: &ThemeTokens) -> Div {
    div()
        .p(theme.card_padding)
        .rounded(theme.radius_md)
        .bg(theme.hover_bg)
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .child(Icon::new(LucideIcon::Lock).size(theme.icon_size_sm).text_color(theme.text_muted))
        .child(div().flex_1().min_w_0().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(t!("settings.rail_footer").to_string()))
}
