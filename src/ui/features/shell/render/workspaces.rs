//! The workspaces' surfaces outside the title bar: the welcome in the center column and the
//! rename dialog over the window.

use super::super::binder::Binder;
use super::super::view::AppView;
use crate::ui::features::workspaces::{render_rename, render_welcome, WorkspaceHandler};
use gpui_kit::*;
use std::rc::Rc;

impl AppView {
    /// The handler of the tabs, their menus, the welcome and the rename dialog.
    pub(super) fn workspace_handler(&self, bind: &Binder) -> WorkspaceHandler {
        Rc::new(bind.with(Self::on_workspace_action))
    }

    /// The active workspace's welcome.
    pub(super) fn workspace_welcome(&self, bind: &Binder) -> AnyElement {
        render_welcome(self.workspaces.current(), &self.workspace_handler(bind), &self.theme).into_any_element()
    }

    /// The rename dialog, while open.
    pub(super) fn workspace_rename(&self, bind: &Binder) -> Option<Stateful<Div>> {
        self.workspaces.renaming.as_ref()?;
        Some(render_rename(&self.workspaces.rename_input, &self.workspace_handler(bind), &self.theme))
    }
}
