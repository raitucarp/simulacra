//! Header, subtitle, level colors and legend around the cadence grid.

use super::section::{render_count_badge, render_section_header, render_section_title};
use crate::domain::activity::{ActivityHeatmap, MAX_ACTIVITY_LEVEL};
use crate::theme::ThemeTokens;
use super::cadence::DaySummary;
use crate::ui::features::guides::{coach_mark, CoachMark};
use crate::ui::icons::LucideIcon;
use jiff::civil::Date;
use gpui_kit::*;
use crate::i18n::t_count;
use rust_i18n::t;

/// Cell color of an intensity level: the empty tone, or the success accent at the
/// level's token opacity.
pub(super) fn level_color(level: u8, theme: &ThemeTokens) -> Rgba {
    let opacity = match level {
        0 => return theme.border_subtle,
        1 => theme.cadence_alpha_1,
        2 => theme.cadence_alpha_2,
        3 => theme.cadence_alpha_3,
        _ => theme.cadence_alpha_4,
    };
    Rgba { a: theme.accent_success.a * opacity, ..theme.accent_success }
}

/// The title, the total and (WS4) the view menu.
pub(super) fn render_heatmap_header(total: usize, posts_only: bool, picker: Option<AnyElement>, theme: &ThemeTokens) -> Div {
    let count = if posts_only { t_count("cadence.badge", total) } else { t!("cadence.badge_activity", count = total).to_string() };
    let badge = render_count_badge(count, theme.accent_success, theme).rounded(theme.radius_full);
    render_section_header(
        render_section_title(
            LucideIcon::Calendar,
            theme.accent_success,
            t!("sidebar.thought_cadence_title").to_string(),
            theme,
        )
        .children(coach_mark(CoachMark::Cadence, theme)),
        div().flex().items_center().gap(theme.spacing_xs).child(badge).children(picker),
    )
}

pub(super) fn render_subtitle(heatmap: &ActivityHeatmap, selected: Option<Date>, summary: DaySummary, theme: &ThemeTokens) -> Div {
    let subtitle = match selected {
        Some(day) => summary(day, heatmap.count_on(day)),
        None => t!("cadence.hint").to_string(),
    };
    div().text_size(theme.font_size_label).text_color(theme.text_muted).child(subtitle)
}

fn legend_swatch(color: Rgba, theme: &ThemeTokens) -> Div {
    div()
        .w(theme.cadence_cell_size)
        .h(theme.cadence_cell_size)
        .rounded(theme.heatmap_cell_radius)
        .bg(color)
}

pub(super) fn render_legend(theme: &ThemeTokens) -> Div {
    div()
        .flex()
        .items_center()
        .justify_end()
        .gap(theme.spacing_xs)
        .pt(theme.spacing_xs)
        .text_size(theme.font_size_label)
        .text_color(theme.text_muted)
        .child(t!("cadence.less").to_string())
        .children((0..=MAX_ACTIVITY_LEVEL).map(|level| legend_swatch(level_color(level, theme), theme)))
        .child(t!("cadence.more").to_string())
}
