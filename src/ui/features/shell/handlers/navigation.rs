//! Network and navigation handlers: workspace switching, nav tabs and sidebar shortcuts.

use super::super::view::AppView;
use crate::domain::{NetworkId, ProfileId};
use crate::state::NavigationTab;
use crate::ui::features::roster::LabMode;
use crate::ui::features::composer::ComposerModalMode;
use crate::ui::features::settings::SettingsTab;
use gpui_kit::*;

impl AppView {
    /// Switches to `net_id` and keeps the lab selection valid in the new network. A thread
    /// left open from the previous network closes: it would sit beside a feed it is not in.
    pub(crate) fn select_network(&mut self, net_id: NetworkId, window: &mut Window, cx: &mut Context<Self>) {
        let _ = self.state.switch_network(&net_id);
        self.chrome.workspace_menu.close();
        let open_elsewhere = self.feed.selected_thread_post_id.as_ref().and_then(|id| self.state.get_post(id)).is_some_and(|post| post.network_id != net_id);
        if open_elsewhere {
            self.feed.selected_thread_post_id = None;
        }
        let mode = self.current_lab_mode();
        self.ensure_valid_lab_selection(mode, window, cx);
        cx.notify();
    }

    /// Navigates to `tab`; "Appearance" opens the settings modal instead. A post's atomicity
    /// sheet closes: it belongs to the place it was opened from.
    pub(crate) fn select_nav(&mut self, tab: NavigationTab, window: &mut Window, cx: &mut Context<Self>) {
        let tab = if tab == NavigationTab::Journey && !self.journey_enabled() { NavigationTab::Timeline } else { tab }; // WS4: hidden while off
        if tab == NavigationTab::Appearance {
            if !self.chrome.is_settings_open {
                self.revert_settings_draft(window, cx); // U-03: an open Settings keeps its unsaved AI changes
            }
            self.chrome.is_settings_open = true;
            self.chrome.active_settings_tab = SettingsTab::Appearance;
            window.focus(&self.settings_ui.rail_focus, cx);
            cx.notify();
            return;
        }
        self.close_forge(window, cx);
        self.thinking.atomic_sheet = None;
        self.state.active_tab = tab;
        self.follow_place(tab, cx); // workspaces: the welcome closes, a place elsewhere switches
        if tab == NavigationTab::AgentLab {
            self.ensure_valid_lab_selection(LabMode::NetworkAgents, window, cx);
        } else if tab == NavigationTab::PersonaLab {
            // Default to selecting the currently active user persona when opening Persona Lab
            let active_id = self.state.active_profile_id.clone();
            self.select_lab_profile(active_id, window, cx);
        } else if tab == NavigationTab::Search {
            self.open_search_page(window, cx); // Q4
        } else if tab == NavigationTab::Canvas {
            self.open_canvas_page(window, cx); // research canvases
        } else if tab == NavigationTab::Alchemy {
            self.alchemy_panel(window, cx);
        } else if tab == NavigationTab::Docs {
            self.focus_docs(window, cx); // WS6
        } else if tab == NavigationTab::MindGraph {
            self.graph.panel.update(cx, |panel, cx| panel.fit_to_view(cx));
        } else if tab == NavigationTab::Frames {
            (self.frames.board, self.frames.writing) = (None, None); // the Frames place opens on its list
        }
        cx.notify();
    }

    /// Opens the composer modal for a new thread; while it is open, goes back to it instead of
    /// clearing it (U-01: Ctrl+N used to throw the thread away).
    pub(crate) fn new_thread(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.composer_modal.read(cx).is_open() {
            return self.composer_modal.update(cx, |panel, cx| panel.focus_open(window, cx));
        }
        self.open_composer_modal(ComposerModalMode::NewThread, window, cx);
    }

    /// Opens `agent_id` in the Agent Lab (Mind Graph agent nodes).
    pub(crate) fn select_sidebar_agent(&mut self, agent_id: ProfileId, window: &mut Window, cx: &mut Context<Self>) {
        self.close_forge(window, cx);
        self.state.active_tab = NavigationTab::AgentLab;
        self.follow_place(NavigationTab::AgentLab, cx);
        self.select_lab_profile(agent_id, window, cx);
    }

    /// Cycles the active persona, following it in the Persona Lab when open.
    pub(crate) fn switch_persona(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(new_id) = self.state.cycle_active_persona() {
            if self.state.active_tab == NavigationTab::PersonaLab {
                self.select_lab_profile(new_id, window, cx);
            }
            cx.notify();
        }
    }
}
