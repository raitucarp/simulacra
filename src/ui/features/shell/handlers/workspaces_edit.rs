//! Customizing workspaces: what a tab's right-click menu changes, "+", and the rename dialog.

use super::super::consts::LAYOUT_IDS;
use super::super::view::AppView;
use crate::ui::components::persisted_split::reset_panel_layout;
use crate::ui::features::workspaces::{copy_name, display_name, kind_icon_key, new_workspace_name, Workspace, WorkspaceAction, WorkspaceKind};
use gpui_kit::*;

impl AppView {
    /// The changes of a tab's menu (Icon, Places, Layout, Duplicate, Reset, Hide, Delete).
    pub(in crate::ui::features::shell) fn edit_workspace_from_menu(&mut self, action: WorkspaceAction, window: &mut Window, cx: &mut Context<Self>) {
        let prefs = &self.workspaces.prefs;
        let was_active = prefs.active.clone();
        let undo = self.workspace_undo_point(&action); // U-09
        let next = match action {
            WorkspaceAction::Icon(id, key) => prefs.with(&id, |ws| ws.icon = (key != kind_icon_key(ws.kind)).then(|| key.to_string())),
            WorkspaceAction::Place(id, key) => prefs.with(&id, |ws| *ws = ws.with_place_toggled(key)),
            WorkspaceAction::Layout(id, preset) => prefs.with(&id, |ws| ws.layout = preset.layout()),
            WorkspaceAction::Duplicate(id) => prefs.get(&id).map(copy_name).map_or_else(|| prefs.clone(), |name| prefs.with_duplicate(&id, name).0),
            WorkspaceAction::Reset(id) => {
                self.reset_workspace_widths(&id, cx);
                self.workspaces.prefs.with(&id, |ws| *ws = ws.reset())
            }
            WorkspaceAction::Hide(id) => prefs.with(&id, |ws| ws.hidden = true),
            WorkspaceAction::Delete(id) => {
                self.reset_workspace_widths(&id, cx);
                self.workspaces.prefs.without(&id)
            }
            WorkspaceAction::ResetWidths(id) => {
                self.reset_workspace_widths(&id, cx);
                return;
            }
            _ => return,
        };
        self.set_workspaces(next, cx);
        if self.workspaces.prefs.active != was_active {
            self.enter_workspace(window, cx);
        } else if self.workspaces.current().place_keys().is_empty() {
            self.workspaces.welcome = true;
        }
        self.offer_workspace_undo(undo, window, cx);
    }

    /// "+": a workspace of your own, starting with the active one's places, entered at once.
    pub(in crate::ui::features::shell) fn add_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prefs = &self.workspaces.prefs;
        let current = prefs.current();
        let places = Some(current.place_keys().into_iter().map(str::to_string).collect());
        let fresh = Workspace { name: Some(new_workspace_name(prefs)), places, ..Workspace::builtin(current.kind) };
        let (next, _) = prefs.with_added(fresh, Some(&current.id.clone()));
        self.set_workspaces(next, cx);
        self.enter_workspace(window, cx);
    }

    /// Forgets the column widths workspace `id` saved (Write keeps the app's own layout ids).
    pub(in crate::ui::features::shell) fn reset_workspace_widths(&mut self, id: &str, cx: &mut Context<Self>) {
        for base in LAYOUT_IDS {
            reset_panel_layout(&workspace_layout_id(base, id), cx);
        }
    }

    /// Opens the rename dialog on workspace `id`, its current name selected for typing over.
    pub(in crate::ui::features::shell) fn open_workspace_rename(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.workspaces.prefs.get(&id).map(display_name) else { return };
        self.workspaces.renaming = Some(id);
        self.workspaces.rename_input.update(cx, |input, cx| {
            input.set_value(name, window, cx);
            input.focus(window, cx);
        });
        cx.notify();
    }

    /// Saves the typed name; an empty one gives a built-in its own name back.
    pub(in crate::ui::features::shell) fn save_workspace_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.workspaces.renaming.clone() else { return };
        let typed = self.workspaces.rename_input.read(cx).value().trim().to_string();
        let prefs = self.workspaces.prefs.with(&id, |ws| {
            ws.name = match typed.is_empty() {
                true if !ws.is_builtin() => ws.name.clone(),
                true => None,
                false => Some(typed),
            };
        });
        self.set_workspaces(prefs, cx);
        self.close_workspace_rename(window, cx);
    }

    pub(in crate::ui::features::shell) fn close_workspace_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.workspaces.renaming = None;
        window.focus(&self.palette.shell_focus, cx);
        cx.notify();
    }

    /// The layout id of the columns `base` in the active workspace.
    pub(in crate::ui::features::shell) fn active_layout_id(&self, base: &str) -> String {
        workspace_layout_id(base, &self.workspaces.prefs.active)
    }
}

/// The layout id of the columns `base` in workspace `id`: Write keeps the app's own ids, so
/// the widths saved before workspaces existed stay with it.
fn workspace_layout_id(base: &str, id: &str) -> String {
    if id == WorkspaceKind::Write.key() { base.to_string() } else { format!("{base}@{id}") }
}
