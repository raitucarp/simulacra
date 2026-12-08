//! The Timeline tab: one post's version tree (branching where a version was edited from an
//! older one) beside the comparison of version A (picked by its row) and version B (its
//! compare button), inline or side by side; then its changelog, "Restore as a new version"
//! and, while the version shown has no note, asking an agent to write one.

use super::diff::{mode_switch, render_ops};
use super::{send, VersionsEvent, VersionsView};
use crate::domain::data::history::{Version, VersionKind};
use crate::theme::ThemeTokens;
use crate::ui::components::{art_state, ArtState};
use crate::ui::dev_ids;
use crate::ui::features::composer::version_label;
use crate::ui::features::data::{render_edit_log, render_stats, tr, version_list_column, DataAction, HistorySheet};
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{GuideKey, Illustration};
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;

/// What the tab shows of the post picked.
pub struct TimelineView<'a> {
    pub sheet: &'a HistorySheet,
    /// The tree's row clicks, as the history sheet sends them.
    pub on_data: DataAction,
    /// The user wrote it (an older version can be restored).
    pub own: bool,
    /// The version shown has no note and an agent can write one.
    pub can_draft: bool,
}

fn side_name(version: &Version) -> String {
    match (version.number, version.kind) {
        (Some(number), _) => version_label(number),
        (None, VersionKind::Current) => tr("data.history.current"),
        (None, _) => tr("data.history.earlier"),
    }
}

fn comparison(timeline: &TimelineView<'_>, view: &VersionsView<'_>, theme: &ThemeTokens) -> Div {
    let sheet = timeline.sheet;
    let last = sheet.versions.len().saturating_sub(1);
    let (a, b) = (&sheet.versions[sheet.selected.min(last)], &sheet.versions[sheet.compare.min(last)]);
    let title = div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("data.history.changes_between", from = side_name(a), to = side_name(b)).to_string());
    let body = match sheet.diff() {
        Some(ops) => div().flex().flex_col().gap(theme.spacing_xs).child(render_stats(&ops, theme)).child(render_ops(&ops, view.diff_mode, theme)),
        None => div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(tr("data.history.same_version")),
    };
    let top = div().flex().flex_wrap().items_center().justify_between().gap(theme.control_gap).child(title).child(mode_switch(view.diff_mode, &view.on_event, theme));
    div().flex_1().min_w(theme.history_list_width).flex().flex_col().gap(theme.stack_gap).child(top).child(body)
}

fn actions(timeline: &TimelineView<'_>, view: &VersionsView<'_>, theme: &ThemeTokens) -> Div {
    let restore = send(&view.on_event, VersionsEvent::Restore);
    let restorable = timeline.own && !timeline.sheet.chose_current();
    let restore = Button::new(dev_ids::VERSIONS_RESTORE).primary().small().icon(LucideIcon::RotateCcw.icon()).label(tr("versions.restore")).disabled(!restorable).on_click(move |_, w, cx| restore(w, cx));
    let post = match &timeline.sheet.subject {
        crate::domain::data::history::RevisionSubject::Post(id) => Some(id.clone()),
        crate::domain::data::history::RevisionSubject::Document(_) => None,
    };
    let draft = post.filter(|_| timeline.can_draft).map(|post| {
        let click = send(&view.on_event, VersionsEvent::DraftNote(post));
        Button::new(dev_ids::VERSIONS_DRAFT_NOTE).ghost().small().icon(LucideIcon::Sparkles.icon()).label(tr("versions.draft_note")).on_click(move |_, w, cx| click(w, cx))
    });
    div().flex().flex_wrap().gap(theme.spacing_2xs).children(draft).child(restore)
}

/// The tab's body.
pub(super) fn render_timeline(view: &VersionsView<'_>, theme: &ThemeTokens) -> Div {
    let Some(timeline) = &view.timeline else {
        let empty = ArtState::titled(Illustration::scene(GuideKey::Versions), tr("versions.timeline.pick_title"), tr("versions.timeline.pick_hint"));
        return art_state(empty, theme).py(theme.section_gap);
    };
    let title = div().text_size(theme.font_size_md).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(timeline.sheet.title.clone());
    let grid = div().flex().flex_wrap().items_start().gap(theme.section_gap).child(version_list_column(timeline.sheet, &timeline.on_data, theme)).child(comparison(timeline, view, theme));
    let log = render_edit_log(&timeline.sheet.log, theme);
    let card = div().flex().flex_col().gap(theme.section_gap).p(theme.card_padding).rounded(theme.radius_md).bg(theme.bg_card).border(theme.border_width_hairline).border_color(theme.border_subtle);
    card.child(div().flex().items_center().justify_between().gap(theme.control_gap).child(title).child(actions(timeline, view, theme))).child(grid).children(log)
}
