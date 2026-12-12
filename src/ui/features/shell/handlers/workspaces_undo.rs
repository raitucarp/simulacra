//! Taking a workspace Reset or Delete back (U-09): both say so with the shared Undo toast, and
//! Undo puts every workspace back as it was (the column widths a Reset forgot stay forgotten).

use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::ui::features::workspaces::{WorkspaceAction, WorkspacePrefs};
use crate::ui::feedback::{undo_toast, UndoToast};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// The workspaces before a change, and what the toast says of it.
pub(in crate::ui::features::shell) struct WorkspaceUndo(WorkspacePrefs, &'static str);

impl AppView {
    /// The workspaces as they stand, when `action` resets or deletes one.
    pub(in crate::ui::features::shell) fn workspace_undo_point(&self, action: &WorkspaceAction) -> Option<WorkspaceUndo> {
        let key = match action {
            WorkspaceAction::Reset(_) => "workspaces.undo.reset",
            WorkspaceAction::Delete(_) => "workspaces.undo.deleted",
            _ => return None,
        };
        Some(WorkspaceUndo(self.workspaces.prefs.clone(), key))
    }

    /// "Workspace deleted · Undo" once the change was made.
    pub(in crate::ui::features::shell) fn offer_workspace_undo(&mut self, undo: Option<WorkspaceUndo>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(WorkspaceUndo(before, key)) = undo else { return };
        let shell = cx.entity().downgrade();
        let on_undo = Rc::new(move |window: &mut Window, cx: &mut App| {
            let before = before.clone();
            let _ = shell.update(cx, |view, cx| {
                let was_active = view.workspaces.prefs.active.clone();
                view.set_workspaces(before, cx);
                if view.workspaces.prefs.active != was_active {
                    view.enter_workspace(window, cx);
                }
            });
        });
        undo_toast(ToastKind::Confirmation, UndoToast { message: t!(key).to_string(), text_size: self.theme.font_size_sm, on_undo, link: None }, window, cx);
    }
}
