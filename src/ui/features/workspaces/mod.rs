//! Workspaces: mode tabs in the title bar (Write · Think · Shape · Map · Know · Agents ·
//! Publish · Automate). Each workspace is a short list of places for the sidebar, the place it
//! opens on, and how its columns are arranged; switching is Ctrl+Alt+1…8, the palette, or a
//! click. Right-click a tab to rename it, change its icon, pick its places or its layout,
//! duplicate, reset or hide it; "+" adds a workspace of your own.
//!
//! - `kind`: the eight built-ins ([`WorkspaceKind`]).
//! - `places`: the place registry; a feature adds its place to a workspace in one line.
//! - `model`, `prefs`, `persist`: what is remembered, as pure data, and its settings row.
//! - `tabs`, `overflow`, `menu`, `welcome`, `rename`: what renders.

mod icons;
mod kind;
mod menu;
mod model;
mod overflow;
mod persist;
mod places;
mod prefs;
mod rename;
mod tabs;
mod welcome;

#[cfg(test)]
mod tests;

pub use icons::{icon_by_key, kind_icon_key, workspace_icon, MORE_ICONS, WORK_ICONS};
pub use kind::WorkspaceKind;
pub use menu::tab_menu_spec;
pub use model::{LayoutPreset, Workspace, WorkspaceLayout};
pub use overflow::overflow_menu_spec;
pub use persist::{load_workspaces, save_workspaces};
pub use places::{default_places, home_of, place_by_key, place_of_tab, Place, PLACES};
pub use prefs::WorkspacePrefs;
pub use rename::render_rename;
pub use tabs::{inline_capacity, inline_ids, render_workspace_tabs};
pub use welcome::render_welcome;

use gpui_kit::{App, Window};
use rust_i18n::t;
use std::rc::Rc;

/// What the tabs, their menus, the welcome and the rename dialog ask the shell to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceAction {
    Switch(String),
    /// "+": a new workspace of your own.
    Add,
    Rename(String),
    RenameSave,
    RenameCancel,
    /// Wear the icon with this key.
    Icon(String, &'static str),
    /// List the place with this key, or stop listing it.
    Place(String, &'static str),
    Layout(String, LayoutPreset),
    ResetWidths(String),
    Duplicate(String),
    Reset(String),
    Hide(String),
    Delete(String),
    /// A place tile of the welcome.
    OpenPlace(&'static str),
    /// "Start" on the welcome.
    Welcomed,
}

/// The shell's handler of [`WorkspaceAction`]s.
pub type WorkspaceHandler = Rc<dyn Fn(WorkspaceAction, &mut Window, &mut App)>;

/// The name `ws` shows: the user's, else its kind's label.
pub fn display_name(ws: &Workspace) -> String {
    let key = ws.kind.label_key();
    ws.name.clone().unwrap_or_else(|| t!(key.as_str()).to_string())
}

/// The name a new workspace gets: "Workspace 3".
pub fn new_workspace_name(prefs: &WorkspacePrefs) -> String {
    let custom = prefs.workspaces.iter().filter(|ws| !ws.is_builtin()).count();
    t!("workspaces.custom_name", n = custom + 1).to_string()
}

/// The name of a copy of `ws`: "Write copy".
pub fn copy_name(ws: &Workspace) -> String {
    t!("workspaces.copy_name", name = display_name(ws)).to_string()
}
