//! The tab menu and the chevron menu keep the menu structure rules, every row has an icon and
//! every word is translated.

use super::super::*;
use super::assert_translated;
use crate::ui::menus::rules::{label_keys, violations};
use crate::ui::menus::{MenuEntry, MenuSpec};
use std::rc::Rc;

fn handler() -> WorkspaceHandler {
    Rc::new(|_, _, _| {})
}

fn assert_tidy(name: &str, spec: &MenuSpec) {
    let problems = violations(spec);
    assert!(problems.is_empty(), "{name}: {problems:#?}");
    for key in label_keys(spec) {
        assert_translated(&key);
    }
    for (_, menu) in spec.menus() {
        for entry in menu.entries() {
            let icon = match entry {
                MenuEntry::Item(item) => item.icon,
                MenuEntry::Submenu(submenu) => submenu.icon,
            };
            assert!(icon.is_some(), "{name}: {} has no icon", entry.label().text);
        }
    }
}

#[test]
fn the_tab_menu_is_tidy_for_built_in_and_custom_workspaces() {
    let (prefs, id) = WorkspacePrefs::default().with_duplicate("know", "Know copy".into());
    for ws in [prefs.get("write").unwrap(), prefs.get("shape").unwrap(), prefs.get(&id).unwrap()] {
        let spec = tab_menu_spec(ws, true, &handler());
        assert_tidy(&ws.id, &spec);
        assert_eq!(spec.reaches("workspace.delete"), !ws.is_builtin(), "only your own workspaces can be deleted");
        for id in ["workspace.rename", "workspace.icon", "workspace.place", "workspace.layout", "workspace.widths", "workspace.duplicate", "workspace.reset", "workspace.hide"] {
            assert!(spec.reaches(id), "{id}");
        }
    }
}

#[test]
fn the_tab_menu_ticks_what_the_workspace_has() {
    let ws = Workspace::builtin(WorkspaceKind::Think).with_place_toggled("rules");
    let spec = tab_menu_spec(&ws, true, &handler());
    let ticked: Vec<String> = spec.items().into_iter().filter(|(_, item)| item.checked == Some(true)).map(|(_, item)| item.label.text.to_string()).collect();
    let places = ["nav.mind_graph", "nav.arena", "nav.frames", "nav.rules"].map(|key| rust_i18n::t!(key).to_string());
    for place in places {
        assert!(ticked.contains(&place), "{place} is ticked");
    }
    let layout = rust_i18n::t!("workspaces.layout.follow").to_string();
    let icon = rust_i18n::t!("workspaces.icon.bulb").to_string();
    assert!(ticked.contains(&layout) && ticked.contains(&icon));
    assert_eq!(ticked.len(), 6, "four places, one layout, one icon");
    let lone = tab_menu_spec(&ws, false, &handler());
    assert!(lone.item("workspace.hide").is_some_and(|item| item.disabled.is_some()), "the last shown workspace cannot hide");
}

#[test]
fn the_chevron_menu_lists_what_does_not_fit_and_what_is_hidden() {
    let prefs = WorkspacePrefs::default().with("publish", |ws| ws.hidden = true);
    let inline = inline_ids(&prefs, 3);
    let spec = overflow_menu_spec(&prefs, &inline, &handler());
    assert_tidy("chevron", &spec);
    let switches = spec.items().into_iter().filter(|(_, item)| item.id.as_ref() == "workspace.switch").count();
    assert_eq!(switches, 5, "four that do not fit, one hidden");
    assert!(spec.reaches("workspace.new"));
}
