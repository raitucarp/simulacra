//! Localized calendar labels for the cadence heatmap, and the dismissible
//! "Showing <date> ×" chip shown above the feed while it is narrowed to one day (its look is
//! shared by the other filter chips there).

use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use jiff::civil::Date;
use gpui_kit::component::Icon;
use gpui_kit::*;
use crate::i18n::plural_key;
use rust_i18n::t;

/// Translation keys of the abbreviated month names, January first.
const MONTH_KEYS: [&str; 12] = [
    "cadence.month_1", "cadence.month_2", "cadence.month_3", "cadence.month_4",
    "cadence.month_5", "cadence.month_6", "cadence.month_7", "cadence.month_8",
    "cadence.month_9", "cadence.month_10", "cadence.month_11", "cadence.month_12",
];

const CHIP_ID: &str = "feed-day-filter-chip";
const CLEAR_ID: &str = "feed-day-filter-clear";
/// Count-aware "N posts on <date>" label (`_one` / `_other` variants).
const DAY_POSTS_KEY: &str = "cadence.day_posts";

/// Callback clearing the day filter.
pub type ClearDayFilterCallback = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Abbreviated, localized name of month `month` (`1..=12`).
pub fn month_label(month: i8) -> String {
    let idx = (month as usize).saturating_sub(1).min(MONTH_KEYS.len() - 1);
    t!(MONTH_KEYS[idx]).to_string()
}

/// `date` written the way the General settings ask ("2026-11-16" by default), like every
/// other date on screen.
pub fn format_day(date: Date) -> String {
    crate::ui::format::date(date)
}

/// "N posts on <date>" summary for a heatmap day.
pub fn day_summary(date: Date, count: u32) -> String {
    let date = format_day(date);
    if count == 0 {
        return t!("cadence.day_none", date = date).to_string();
    }
    let count = count as usize;
    let key = plural_key(DAY_POSTS_KEY, count);
    t!(key.as_str(), count = count, date = date).to_string()
}

/// "Activity on <date>: N", when a day counts more than posts (WS4).
pub fn activity_summary(date: Date, count: u32) -> String {
    t!("cadence.day_activity", date = format_day(date), count = count).to_string()
}

/// Dismissible chip announcing the active day filter.
pub fn render_day_filter_chip(day: Date, on_clear: ClearDayFilterCallback, theme: &ThemeTokens) -> impl IntoElement {
    let clear = chip_clear(theme).id(CLEAR_ID).on_click(move |_, window, cx| on_clear(window, cx));
    filter_chip(CHIP_ID, LucideIcon::Calendar, t!("cadence.showing", date = format_day(day)).to_string(), clear, theme)
}

/// The round × that clears a filter chip (given an id and a click by the caller).
pub fn chip_clear(theme: &ThemeTokens) -> Div {
    div()
        .w(theme.chip_dismiss_size)
        .h(theme.chip_dismiss_size)
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius_full)
        .cursor_pointer()
        .text_color(theme.text_muted)
        .hover(|s| s.bg(theme.hover_bg).text_color(theme.text_primary))
        .child(Icon::new(LucideIcon::X))
}

/// A chip saying what narrows the feed: `icon`, `label`, then its `clear` button.
pub fn filter_chip(id: &'static str, icon: LucideIcon, label: String, clear: impl IntoElement, theme: &ThemeTokens) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(theme.spacing_sm)
        .pl(theme.spacing_md)
        .pr(theme.spacing_xs)
        .py(theme.spacing_2xs)
        .rounded(theme.radius_full)
        .border(theme.border_width_hairline)
        .border_color(theme.accent_success_border)
        .bg(theme.accent_success_subtle)
        .font_family(theme.font_family_ui.clone())
        .text_size(theme.font_size_xs)
        .text_color(theme.text_primary)
        .child(div().w(theme.icon_size_sm).h(theme.icon_size_sm).text_color(theme.accent_success_text).child(Icon::new(icon)))
        .child(label)
        .child(clear)
}

/// The row of filter chips above the feed, or nothing while no filter is on.
pub fn filter_chip_row(chips: Vec<AnyElement>, theme: &ThemeTokens) -> Option<Div> {
    (!chips.is_empty()).then(|| div().w_full().px(theme.panel_padding).py(theme.spacing_sm).flex().flex_wrap().gap(theme.spacing_sm).children(chips))
}
