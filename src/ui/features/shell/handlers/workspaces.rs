//! Workspace switching: entering a workspace (its place, its columns, its welcome), following
//! the place the user opens to the workspace that lists it, and the tabs' actions.

use super::super::view::AppView;
use crate::state::NavigationTab;
use crate::ui::features::command_palette::CommandId;
use crate::ui::features::workspaces::{place_by_key, place_of_tab, WorkspaceAction, WorkspaceKind, WorkspacePrefs};
use gpui_kit::*;

impl AppView {
    /// Root handler of everything the tabs, their menus, the welcome and the rename dialog ask.
    pub(in crate::ui::features::shell) fn on_workspace_action(&mut self, action: WorkspaceAction, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            WorkspaceAction::Switch(id) => self.switch_workspace(&id, window, cx),
            WorkspaceAction::Add => self.add_workspace(window, cx),
            WorkspaceAction::Rename(id) => self.open_workspace_rename(id, window, cx),
            WorkspaceAction::RenameSave => self.save_workspace_rename(window, cx),
            WorkspaceAction::RenameCancel => self.close_workspace_rename(window, cx),
            WorkspaceAction::OpenPlace(key) => self.open_workspace_place(key, window, cx),
            WorkspaceAction::Welcomed => self.finish_workspace_welcome(window, cx),
            other => self.edit_workspace_from_menu(other, window, cx),
        }
    }

    /// Ctrl+Alt+1…8 and the palette's "Switch to …" (`NewWorkspace` adds one).
    pub(in crate::ui::features::shell) fn run_workspace_command(&mut self, id: CommandId, window: &mut Window, cx: &mut Context<Self>) {
        match WorkspaceKind::of_command(id) {
            Some(kind) => self.switch_workspace(kind.key(), window, cx),
            None => self.add_workspace(window, cx),
        }
    }

    /// Replaces the workspaces (saved when changed) and applies the active one's columns.
    pub(in crate::ui::features::shell) fn set_workspaces(&mut self, prefs: WorkspacePrefs, cx: &mut Context<Self>) {
        self.workspaces.update(prefs, &self.state);
        let current = self.workspaces.current();
        self.sidebar.workspace_preference = current.layout.sidebar;
        self.sidebar.workspace_places = Some(current.place_keys().into_iter().filter_map(place_by_key).map(|place| place.key).collect());
        cx.notify();
    }

    /// Makes `id` the active workspace and enters it.
    pub(in crate::ui::features::shell) fn switch_workspace(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let prefs = self.workspaces.prefs.with_active(id);
        self.set_workspaces(prefs, cx);
        self.enter_workspace(window, cx);
    }

    /// Opens the active workspace's place, then its welcome when it was never seen or lists
    /// nothing.
    pub(in crate::ui::features::shell) fn enter_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ws = self.workspaces.current().clone();
        if let Some(place) = ws.opening_place().and_then(place_by_key) {
            if self.state.active_tab != place.tab || self.forge.is_some() {
                self.select_nav(place.tab, window, cx);
            }
        }
        self.workspaces.welcome = !ws.welcomed || ws.place_keys().is_empty();
        cx.notify();
    }

    /// After navigating to `tab`: the welcome closes, and a place the active workspace does
    /// not list switches to the first shown workspace that does; the place is remembered as
    /// where its workspace opens.
    pub(in crate::ui::features::shell) fn follow_place(&mut self, tab: NavigationTab, cx: &mut Context<Self>) {
        self.workspaces.welcome = false;
        let Some(place) = place_of_tab(tab) else { return };
        let prefs = &self.workspaces.prefs;
        let home = if prefs.current().has_place(place.key) { None } else { prefs.visible().find(|ws| ws.has_place(place.key)) };
        let id = home.map_or_else(|| prefs.active.clone(), |ws| ws.id.clone());
        let (next, moved) = (prefs.with_active(&id).with(&id, |ws| ws.default_place = Some(place.key.to_string())), home.is_some());
        self.set_workspaces(next, cx);
        if moved {
            self.flag_workspace_jump(cx); // P17: say where the window went
        }
    }

    /// A tile of the welcome: the place opens (and the welcome counts as seen).
    fn open_workspace_place(&mut self, key: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.mark_workspace_welcomed(cx);
        if let Some(place) = place_by_key(key) {
            self.select_nav(place.tab, window, cx);
        }
        self.workspaces.welcome = false;
    }

    /// "Start": the welcome is seen, and the workspace's place opens.
    fn finish_workspace_welcome(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mark_workspace_welcomed(cx);
        self.enter_workspace(window, cx);
    }

    fn mark_workspace_welcomed(&mut self, cx: &mut Context<Self>) {
        let active = self.workspaces.prefs.active.clone();
        let prefs = self.workspaces.prefs.with(&active, |ws| ws.welcomed = true);
        self.set_workspaces(prefs, cx);
    }
}
