//! The right-click menu of a workspace tab: Rename, Change icon ▸, Places ▸, Layout ▸, then
//! Duplicate, Reset and Hide, and Delete for one the user added.

use super::icons::{icon_label_key, workspace_icon, MORE_ICONS, WORK_ICONS};
use super::kind::WorkspaceKind;
use super::model::{LayoutPreset, Workspace};
use super::places::PLACES;
use super::{WorkspaceAction, WorkspaceHandler};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{MenuItem, MenuSection, MenuSpec, MenuText, Submenu};

/// `item` sending `action` when clicked.
fn sends(item: MenuItem, action: WorkspaceAction, on: &WorkspaceHandler) -> MenuItem {
    let on = on.clone();
    item.on_click(move |window, cx| on(action.clone(), window, cx))
}

fn item(id: &'static str, key: &'static str, icon: LucideIcon) -> MenuItem {
    MenuItem::new(id, MenuText::key(key)).icon(icon)
}

/// Change icon ▸: the built-ins' icons, then more; the one it wears ticked.
fn icon_menu(ws: &Workspace, on: &WorkspaceHandler) -> MenuSpec {
    let current = workspace_icon(ws);
    let section = |label: &'static str, icons: &[(&'static str, LucideIcon)]| {
        let rows = icons.iter().map(|&(key, icon)| {
            let row = MenuItem::new("workspace.icon", MenuText::key(icon_label_key(key))).icon(icon).checked(icon == current);
            sends(row, WorkspaceAction::Icon(ws.id.clone(), key), on)
        });
        MenuSection::labelled(label).entries(rows.collect::<Vec<_>>())
    };
    MenuSpec::new().section(section("workspaces.menu.icons_work", &WORK_ICONS)).section(section("workspaces.menu.icons_more", &MORE_ICONS))
}

/// Places ▸: every place, grouped by the workspace it belongs to, ticked when listed here.
fn places_menu(ws: &Workspace, on: &WorkspaceHandler) -> MenuSpec {
    WorkspaceKind::ALL.into_iter().fold(MenuSpec::new(), |menu, kind| {
        let rows = PLACES.iter().filter(|place| place.home == kind).map(|place| {
            let row = MenuItem::new("workspace.place", MenuText::key(place.label_key)).icon(place.icon).checked(ws.has_place(place.key));
            sends(row, WorkspaceAction::Place(ws.id.clone(), place.key), on)
        });
        let mut section = MenuSection::new().entries(rows.collect::<Vec<_>>());
        section.label = Some(MenuText::key(kind.label_key()));
        menu.section(section)
    })
}

const fn preset_icon(preset: LayoutPreset) -> LucideIcon {
    match preset {
        LayoutPreset::Follow => LucideIcon::Footprints,
        LayoutPreset::Full => LucideIcon::LayoutGrid,
        LayoutPreset::Standard => LucideIcon::PanelLeft,
        LayoutPreset::Focus => LucideIcon::Maximize2,
    }
}

/// Layout ▸: the arrangements (the current one ticked), then the column widths' reset.
fn layout_menu(ws: &Workspace, on: &WorkspaceHandler) -> MenuSpec {
    let current = LayoutPreset::of(ws.layout);
    let presets = LayoutPreset::ALL.map(|preset| {
        let row = MenuItem::new("workspace.layout", MenuText::key(format!("workspaces.layout.{}", preset.key()))).icon(preset_icon(preset)).checked(current == Some(preset));
        sends(row, WorkspaceAction::Layout(ws.id.clone(), preset), on)
    });
    let widths = sends(item("workspace.widths", "workspaces.layout.reset_widths", LucideIcon::RotateCcw), WorkspaceAction::ResetWidths(ws.id.clone()), on);
    MenuSpec::new().section(MenuSection::new().entries(presets)).section(MenuSection::new().entry(widths))
}

/// The menu of the tab of `ws`; `can_hide`: another workspace stays shown.
pub fn tab_menu_spec(ws: &Workspace, can_hide: bool, on: &WorkspaceHandler) -> MenuSpec {
    let id = ws.id.clone();
    let shape = MenuSection::new()
        .entry(sends(item("workspace.rename", "workspaces.menu.rename", LucideIcon::Pencil), WorkspaceAction::Rename(id.clone()), on))
        .entry(Submenu::new("workspace.icons", MenuText::key("workspaces.menu.change_icon"), icon_menu(ws, on)).icon(LucideIcon::Palette))
        .entry(Submenu::new("workspace.places", MenuText::key("workspaces.menu.places"), places_menu(ws, on)).icon(LucideIcon::MapPin))
        .entry(Submenu::new("workspace.layouts", MenuText::key("workspaces.menu.layout"), layout_menu(ws, on)).icon(LucideIcon::LayoutGrid));
    let hide = item("workspace.hide", "workspaces.menu.hide", LucideIcon::EyeOff);
    let hide = if can_hide { sends(hide, WorkspaceAction::Hide(id.clone()), on) } else { hide.disabled_because(MenuText::key("workspaces.menu.hide_last")) };
    let keep = MenuSection::new()
        .entry(sends(item("workspace.duplicate", "workspaces.menu.duplicate", LucideIcon::Copy), WorkspaceAction::Duplicate(id.clone()), on))
        .entry(sends(item("workspace.reset", "workspaces.menu.reset", LucideIcon::RotateCcw), WorkspaceAction::Reset(id.clone()), on))
        .entry(hide);
    let delete = (!ws.is_builtin()).then(|| sends(item("workspace.delete", "workspaces.menu.delete", LucideIcon::Trash).destructive(), WorkspaceAction::Delete(id), on));
    MenuSpec::new().section(shape).section(keep).section(MenuSection::new().entry_opt(delete))
}
