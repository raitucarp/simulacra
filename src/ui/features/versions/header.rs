//! The top of the Versions place: its title and count, and the Stream / Timeline tabs.

use super::{send, VersionsEvent, VersionsTab, VersionsView};
use crate::theme::ThemeTokens;
use crate::ui::components::segmented::{segment_pill, segmented_track, Segment};
use crate::ui::components::{hero_band, observed};
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::*;
use rust_i18n::t;

fn tab_bar(view: &VersionsView<'_>, theme: &ThemeTokens) -> Div {
    let pills = VersionsTab::ALL.map(|tab| {
        let label = tr(&format!("versions.tab.{}", tab.key()));
        let segment = Segment {
            id: dev_ids::item(dev_ids::VERSIONS_TAB, tab.key()),
            icon: match tab {
                VersionsTab::Stream => LucideIcon::RotateCcwClock,
                VersionsTab::Timeline => LucideIcon::GitBranch,
            },
            label: label.clone(),
            active: view.tab == tab,
            active_icon_color: theme.accent_brand,
        };
        observed(segment_pill(segment, theme, send(&view.on_event, VersionsEvent::Tab(tab))).role(Role::Tab).aria_selected(view.tab == tab).aria_label(label))
    });
    segmented_track(theme).children(pills)
}

/// The title band, then the tabs.
pub(super) fn header(view: &VersionsView<'_>, theme: &ThemeTokens) -> Div {
    let title = div().text_size(theme.font_size_xl).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("versions.title").to_string());
    let count = div().text_size(theme.font_size_sm).text_color(theme.text_muted).child(crate::i18n::t_count("versions.count", view.total));
    let subtitle = div().text_size(theme.font_size_sm).text_color(theme.text_secondary).child(t!("versions.subtitle").to_string());
    let titles = div().flex().flex_col().gap(theme.spacing_3xs).child(div().flex().items_baseline().gap(theme.control_gap).child(title).child(count)).child(subtitle);
    div().flex().flex_col().gap(theme.stack_gap).child(hero_band(theme).child(titles)).child(tab_bar(view, theme))
}
