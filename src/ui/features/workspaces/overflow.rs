//! The tab row's chevron menu: the workspaces that do not fit inline, the hidden ones (picking
//! one shows it again) and "New workspace".

use super::icons::workspace_icon;
use super::model::Workspace;
use super::prefs::WorkspacePrefs;
use super::{display_name, WorkspaceAction, WorkspaceHandler};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{MenuItem, MenuSection, MenuSpec, MenuText};

/// The label of `ws`: the translation for a built-in's own name, the user's text otherwise.
fn label(ws: &Workspace) -> MenuText {
    match ws.name {
        Some(_) => MenuText::plain(display_name(ws)),
        None => MenuText::key(ws.kind.label_key()),
    }
}

/// A row switching to `ws` (ticked while active).
fn row(ws: &Workspace, active: &str, on: &WorkspaceHandler) -> MenuItem {
    let (on, id) = (on.clone(), ws.id.clone());
    MenuItem::new("workspace.switch", label(ws))
        .icon(workspace_icon(ws))
        .checked(ws.id == active)
        .on_click(move |window, cx| on(WorkspaceAction::Switch(id.clone()), window, cx))
}

/// The menu; `inline`: the ids the row already shows.
pub fn overflow_menu_spec(prefs: &WorkspacePrefs, inline: &[String], on: &WorkspaceHandler) -> MenuSpec {
    let more = prefs.visible().filter(|ws| !inline.contains(&ws.id)).map(|ws| row(ws, &prefs.active, on)).collect::<Vec<_>>();
    let hidden = prefs.workspaces.iter().filter(|ws| ws.hidden).map(|ws| row(ws, &prefs.active, on)).collect::<Vec<_>>();
    let add = on.clone();
    let new = MenuItem::new("workspace.new", MenuText::key("workspaces.add")).icon(LucideIcon::Plus).on_click(move |window, cx| add(WorkspaceAction::Add, window, cx));
    MenuSpec::new()
        .section(MenuSection::labelled("workspaces.menu.more").entries(more))
        .section(MenuSection::labelled("workspaces.menu.hidden").entries(hidden))
        .section(MenuSection::new().entry(new))
}
