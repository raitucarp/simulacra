//! [`WorkspacesHost`]: what the shell keeps for the workspace tabs: the stored workspaces,
//! whether the active one's welcome is showing, and the rename dialog.

use super::view::AppView;
use crate::state::AppState;
use crate::ui::features::workspaces::{load_workspaces, save_workspaces, Workspace, WorkspacePrefs};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use rust_i18n::t;

/// The workspaces of one window.
pub struct WorkspacesHost {
    pub prefs: WorkspacePrefs,
    /// The active workspace's welcome fills the center column.
    pub welcome: bool,
    /// The workspace being renamed, while the dialog is open.
    pub renaming: Option<String>,
    pub rename_input: Entity<InputState>,
}

impl WorkspacesHost {
    /// The stored workspaces, and the rename field (Enter saves it).
    pub(super) fn new(state: &AppState, window: &mut Window, cx: &mut Context<AppView>) -> (Self, Subscription) {
        let rename_input = cx.new(|cx| InputState::new(window, cx).placeholder(t!("workspaces.rename.placeholder").to_string()));
        let subscription = cx.subscribe_in(&rename_input, window, |this: &mut AppView, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.save_workspace_rename(window, cx);
            }
        });
        let host = Self { prefs: load_workspaces(state.db.as_ref()), welcome: false, renaming: None, rename_input };
        (host, subscription)
    }

    /// The active workspace.
    pub fn current(&self) -> &Workspace {
        self.prefs.current()
    }

    /// Replaces the prefs and saves them when they changed.
    pub(super) fn update(&mut self, prefs: WorkspacePrefs, state: &AppState) {
        if prefs != self.prefs {
            save_workspaces(state.db.as_ref(), &prefs);
            self.prefs = prefs;
        }
    }
}
