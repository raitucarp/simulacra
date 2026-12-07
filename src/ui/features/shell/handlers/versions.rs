//! The Versions place's events in the shell (immutable posts): tabs, filters, folding diffs,
//! the timeline's comparison and "Restore as a new version"; and a post's version entries in
//! its "…" menu (Timeline, Compare with, Lock this post).

use super::super::view::AppView;
use crate::domain::data::history::RevisionId;
use crate::domain::PostId;
use crate::state::NavigationTab;
use crate::ui::features::composer::version_label;
use crate::ui::features::data::{tr, DataEvent, VersionsMenuEvent};
use crate::ui::features::versions::{VersionsEvent, VersionsTab};
use gpui_kit::*;
use rust_i18n::t;

impl AppView {
    pub(in crate::ui::features::shell) fn on_versions_event(&mut self, event: VersionsEvent, window: &mut Window, cx: &mut Context<Self>) {
        let host = &mut self.versions;
        match event {
            VersionsEvent::Tab(tab) => host.tab = tab,
            VersionsEvent::Who(who) => host.filter.who = who,
            VersionsEvent::Bump(bump) => host.filter.bump = bump,
            VersionsEvent::Window(range) => host.filter.window = range,
            VersionsEvent::ToggleDiff(key) => {
                if !host.expanded.remove(&key) {
                    host.expanded.insert(key);
                }
            }
            VersionsEvent::DiffMode(mode) => host.diff_mode = mode,
            VersionsEvent::OpenTimeline(id) => self.open_versions_timeline(&id, None),
            VersionsEvent::Pick(index) => host.timeline.iter_mut().for_each(|sheet| sheet.pick(index, false)),
            VersionsEvent::Compare(index) => host.timeline.iter_mut().for_each(|sheet| sheet.pick(index, true)),
            VersionsEvent::Restore => self.restore_picked_version(window, cx),
            VersionsEvent::DraftNote(id) => self.ask_for_note(&id, window, cx),
            VersionsEvent::OpenPost(id) => {
                self.select_nav(NavigationTab::Timeline, window, cx);
                self.select_post(id, window, cx);
            }
        }
        cx.notify();
    }

    /// The timeline's row clicks, sent as the history sheet sends them.
    pub(in crate::ui::features::shell) fn on_timeline_data(&mut self, event: DataEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            DataEvent::SelectVersion(index) => self.on_versions_event(VersionsEvent::Pick(index), window, cx),
            DataEvent::CompareWith(index) => self.on_versions_event(VersionsEvent::Compare(index), window, cx),
            _ => {}
        }
    }

    /// Shows the timeline of the post `id`, comparing the version `with` (when given) to the
    /// one it shows.
    pub(in crate::ui::features::shell) fn open_versions_timeline(&mut self, id: &PostId, with: Option<&RevisionId>) {
        let mut sheet = self.timeline_sheet(id);
        if let (Some(sheet), Some(with)) = (sheet.as_mut(), with) {
            if let Some(index) = sheet.versions.iter().position(|v| v.revision.as_ref() == Some(with)) {
                sheet.pick(index, false);
            }
        }
        self.versions.timeline = sheet;
        self.versions.tab = VersionsTab::Timeline;
    }

    fn restore_picked_version(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sheet) = &self.versions.timeline else { return };
        let crate::domain::data::history::RevisionSubject::Post(id) = sheet.subject.clone() else { return };
        let Some(revision) = sheet.versions.get(sheet.selected).and_then(|v| v.revision.clone()) else { return };
        self.restore_as_new_version(&id, &revision, window, cx);
    }

    /// Brings the kept version `revision` of the post `id` back as a new version.
    pub(in crate::ui::features::shell) fn restore_as_new_version(&mut self, id: &PostId, revision: &RevisionId, window: &mut Window, cx: &mut Context<Self>) {
        let number = self.state.post_revisions(id).iter().find(|r| &r.id == revision).and_then(|r| r.version);
        let note = number.map(|n| t!("versions.restored_note", version = version_label(n)).to_string()).unwrap_or_default();
        let text = match self.state.restore_as_new_version(id, revision, &note, jiff::Timestamp::now()) {
            Ok(Some(_)) => {
                *self.data.revision_counts.entry(id.as_str().to_string()).or_default() += 1;
                tr("versions.restored")
            }
            Ok(None) => tr("data.history.same_version"),
            Err(err) => t!("data.history.restore_failed", reason = err.to_string()).to_string(),
        };
        if self.versions.timeline.as_ref().is_some_and(|sheet| sheet.subject == crate::domain::data::history::RevisionSubject::Post(id.clone())) {
            self.versions.timeline = self.timeline_sheet(id);
        }
        self.notify_data(text, window, cx);
    }

    /// A post's version entries in its "…" menu.
    pub(in crate::ui::features::shell) fn on_versions_menu(&mut self, event: VersionsMenuEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            VersionsMenuEvent::Timeline(id) => {
                self.select_nav(NavigationTab::Versions, window, cx);
                self.open_versions_timeline(&id, None);
            }
            VersionsMenuEvent::Compare(id, with) => {
                self.select_nav(NavigationTab::Versions, window, cx);
                self.open_versions_timeline(&id, Some(&with));
            }
            VersionsMenuEvent::Lock(id, on) => {
                let key = if on { "versions.locked" } else { "versions.unlocked" };
                match self.state.set_post_immutable(&id, on) {
                    Ok(_) => self.notify_data(tr(key), window, cx),
                    Err(err) => self.notify_data(err.to_string(), window, cx),
                }
            }
            VersionsMenuEvent::Revise(id, focus) => self.ask_for_revision(&id, focus, window, cx),
        }
        cx.notify();
    }
}
