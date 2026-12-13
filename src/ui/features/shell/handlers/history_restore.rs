//! P17 (U-45): bringing a place back as it was left (its screen, workspace, open thread,
//! document or canvas, the stream's scroll and the docs page), and the "Moved to …" pill
//! when going somewhere changed the workspace.

use super::super::history_host::JUMP_PILL_MILLIS;
use super::super::view::AppView;
use crate::state::NavigationTab;
use crate::ui::features::history::{Arrival, Details, Focus, Jump, Visit};
use crate::ui::features::workspaces::{display_name, workspace_icon};
use gpui_kit::*;
use std::time::Duration;

impl AppView {
    /// Shows `visit` as it was left. What cannot come back (a deleted post, a hidden
    /// workspace) is left out, and the place shown then takes the visit's spot.
    pub(in crate::ui::features::shell) fn restore_visit(&mut self, visit: Visit, window: &mut Window, cx: &mut Context<Self>) {
        let before = self.workspaces.prefs.active.clone();
        let place = visit.place;
        if self.state.active_tab != place.tab || self.forge.is_some() || self.workspaces.welcome {
            self.select_nav(place.tab, window, cx);
        }
        self.restore_focus(place.tab, place.focus, window, cx);
        if place.workspace != self.workspaces.prefs.active && self.workspaces.prefs.visible().any(|ws| ws.id == place.workspace) {
            self.set_workspaces(self.workspaces.prefs.with_active(&place.workspace), cx);
        }
        self.restore_details(place.tab, visit.details, window, cx);
        self.history.arrival = Some(Arrival::Quiet);
        match self.workspaces.prefs.active != before {
            true => self.flag_workspace_jump(cx),
            false => self.history.jump = None, // a switch on the way that ended where it began
        }
        cx.notify();
    }

    fn restore_focus(&mut self, tab: NavigationTab, focus: Focus, window: &mut Window, cx: &mut Context<Self>) {
        match focus {
            Focus::Thread(id) if self.state.get_post(&id).is_some() => {
                if self.feed.selected_thread_post_id.as_ref() != Some(&id) {
                    self.feed.inspector_expanded = false;
                }
                self.feed.selected_thread_post_id = Some(id);
            }
            Focus::Document(id) if self.vault.panel.read(cx).open_documents().first() != Some(&id) => self.open_vault_document(&id, window, cx),
            Focus::Canvas(id) if self.state.get_post(&id).is_some() => {
                if let Some(host) = self.canvas.as_mut() {
                    host.open = Some(id);
                }
                self.canvas_changed(cx);
            }
            Focus::None if tab == NavigationTab::Timeline => self.feed.selected_thread_post_id = None,
            _ => {}
        }
    }

    /// The stream's scroll on the Timeline, the page on the docs.
    fn restore_details(&mut self, tab: NavigationTab, details: Details, window: &mut Window, cx: &mut Context<Self>) {
        if let (NavigationTab::Docs, Some(page)) = (tab, details.docs_page) {
            if let Some(panel) = self.docs.panel.clone() {
                panel.update(cx, |panel, cx| panel.resume(&page, cx));
            }
        }
        let Some(offset) = details.stream.filter(|_| tab == NavigationTab::Timeline) else { return };
        self.feed.feed_visible_count = self.feed.feed_visible_count.max(offset.item_ix + 1);
        cx.defer_in(window, move |this, _, cx| {
            this.sync_stream(cx); // after a cleared search re-windows the stream
            this.feed.stream.scroll_to(offset);
            cx.notify();
        });
    }

    /// Shows "Moved to <workspace>" for a moment: going somewhere changed the workspace.
    pub(in crate::ui::features::shell) fn flag_workspace_jump(&mut self, cx: &mut Context<Self>) {
        let ws = self.workspaces.current();
        let (name, icon) = (display_name(ws), workspace_icon(ws));
        self.history.jumps += 1;
        let key = self.history.jumps;
        self.history.jump = Some(Jump { name, icon, key });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(JUMP_PILL_MILLIS)).await;
            let _ = this.update(cx, |this, cx| {
                if this.history.jump.as_ref().is_some_and(|jump| jump.key == key) {
                    this.history.jump = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }
}
