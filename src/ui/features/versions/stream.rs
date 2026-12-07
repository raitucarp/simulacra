//! The Stream tab: the filters and the diff switch, then every version grouped by day, each
//! day's entries in a grid. With no version yet, the empty state says how versions come.

use super::diff::mode_switch;
use super::entry::render_entry;
use super::filters::render_filters;
use super::VersionsView;
use crate::domain::data::history::stream::DayGroup;
use crate::theme::ThemeTokens;
use crate::ui::components::{art_note, art_state, ArtState};
use crate::ui::features::data::{format_date, tr};
use crate::ui::illustration::{EmptyKey, Illustration, SpotKey};
use gpui_kit::*;

fn day_section(group: &DayGroup, view: &VersionsView<'_>, theme: &ThemeTokens) -> Div {
    let when = group.events.first().map(|event| format_date(event.at)).unwrap_or_default();
    let heading = div().flex().items_baseline().gap(theme.control_gap).child(div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_secondary).child(when)).child(div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(crate::i18n::t_count("versions.count", group.events.len())));
    let name = |id: &str| view.names.get(id).cloned().unwrap_or_else(|| tr("versions.unknown_author"));
    let entries = group.events.iter().map(|event| render_entry(event, &name(event.author.id.as_str()), view, theme));
    div().flex().flex_col().gap(theme.spacing_xs).child(heading).child(div().flex().flex_wrap().items_start().gap(theme.stack_gap).children(entries))
}

/// The tab's body.
pub(super) fn render_stream(view: &VersionsView<'_>, theme: &ThemeTokens) -> Div {
    if view.total == 0 {
        let empty = ArtState::titled(Illustration::empty(EmptyKey::NoVersions), tr("versions.empty.title"), tr("versions.empty.hint"));
        return art_state(empty, theme).py(theme.section_gap);
    }
    let controls = div().flex().flex_col().gap(theme.spacing_xs).child(render_filters(view, theme)).child(mode_switch(view.diff_mode, &view.on_event, theme));
    let body = if view.days.is_empty() {
        div().child(art_note(Illustration::spot(SpotKey::Calm), tr("versions.no_match"), theme))
    } else {
        div().flex().flex_col().gap(theme.section_gap).children(view.days.iter().map(|group| day_section(group, view, theme)))
    };
    div().flex().flex_col().gap(theme.section_gap).child(controls).child(body)
}
