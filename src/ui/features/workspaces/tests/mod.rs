//! Workspaces: the place registry and the default mapping, the stored prefs (round trips,
//! lenient parsing, pure updates), and the menus' structure and words.

mod menus;
mod prefs;

use super::*;
use crate::i18n::Language;
use crate::state::NavigationTab;
use std::collections::HashSet;

/// `key` is translated in every locale.
pub(super) fn assert_translated(key: &str) {
    for language in Language::ALL {
        assert!(crate::_rust_i18n_try_translate(language.code(), key).is_some(), "{key} missing in {}", language.code());
    }
}

#[test]
fn every_place_has_a_unique_key_tab_and_command() {
    let keys: HashSet<&str> = PLACES.iter().map(|place| place.key).collect();
    let tabs: HashSet<String> = PLACES.iter().map(|place| format!("{:?}", place.tab)).collect();
    let commands: HashSet<_> = PLACES.iter().map(|place| place.command).collect();
    assert_eq!((keys.len(), tabs.len(), commands.len()), (PLACES.len(), PLACES.len(), PLACES.len()));
    for place in PLACES {
        assert_eq!(place_by_key(place.key), Some(place));
        assert_eq!(place_of_tab(place.tab), Some(place));
        assert_eq!(home_of(place.key), Some(place.home));
        assert_translated(place.label_key);
    }
    assert_eq!(place_of_tab(NavigationTab::PersonaLab).map(|place| place.key), Some("agents"), "the Persona Lab is part of Agents");
    assert_eq!(place_of_tab(NavigationTab::Docs), None);
}

#[test]
fn the_default_mapping_puts_each_place_in_its_workspace() {
    let expected: [(WorkspaceKind, &[&str]); 8] = [
        (WorkspaceKind::Write, &["timeline", "journal", "tasks", "journey"]),
        (WorkspaceKind::Think, &["mind_graph", "arena", "frames"]),
        (WorkspaceKind::Shape, &["alchemy", "text_studio"]),
        (WorkspaceKind::Map, &["canvas"]),
        (WorkspaceKind::Know, &["search", "knowledge", "review", "insights", "versions"]),
        (WorkspaceKind::Agents, &["agents"]),
        (WorkspaceKind::Publish, &["publications"]),
        (WorkspaceKind::Automate, &["rules"]),
    ];
    for (kind, places) in expected {
        assert_eq!(default_places(kind), places.to_vec(), "{kind:?}");
    }
    let listed: usize = WorkspaceKind::ALL.iter().map(|kind| default_places(*kind).len()).sum();
    assert_eq!(listed, PLACES.len(), "every place belongs to exactly one workspace");
}

#[test]
fn every_kind_has_its_key_words_art_icon_and_command() {
    let keys: HashSet<&str> = WorkspaceKind::ALL.iter().map(|kind| kind.key()).collect();
    assert_eq!(keys.len(), 8);
    for (at, kind) in WorkspaceKind::ALL.into_iter().enumerate() {
        assert_eq!(WorkspaceKind::from_key(kind.key()), Some(kind));
        assert_eq!(WorkspaceKind::of_command(kind.command()), Some(kind));
        assert_eq!(crate::ui::keymap::shortcut_for(kind.command()), Some(format!("secondary-alt-{}", at + 1)).as_deref());
        assert!(std::path::Path::new("assets").join(kind.art().path()).is_file(), "{kind:?} welcome art");
        assert_eq!(icon_by_key(kind_icon_key(kind)), Some(kind.icon()), "{kind:?} icon is offered");
        for key in [kind.label_key(), kind.welcome_key("title"), kind.welcome_key("body")] {
            assert_translated(&key);
        }
    }
    for key in ["workspaces.welcome.custom.body", "workspaces.welcome.coming", "workspaces.welcome.empty", "workspaces.welcome.start", "workspaces.rename.title", "workspaces.rename.placeholder", "workspaces.rename.save", "workspaces.rename.cancel", "workspaces.overflow", "workspaces.add", "workspaces.custom_name", "workspaces.copy_name"] {
        assert_translated(key);
    }
}

#[test]
fn the_tab_row_keeps_the_active_workspace_inline() {
    let prefs = WorkspacePrefs::default();
    assert_eq!(inline_ids(&prefs, 3), vec!["write", "think", "shape"]);
    let on_automate = prefs.with_active("automate");
    assert_eq!(inline_ids(&on_automate, 3), vec!["write", "think", "automate"]);
    assert_eq!(inline_ids(&on_automate, 1), vec!["automate"]);
    assert_eq!(inline_ids(&prefs, 20).len(), 8);
}

#[test]
fn frames_is_a_place_of_think_that_opens_the_frames_screen() {
    let place = place_by_key("frames").expect("the Frames place");
    assert_eq!((place.tab, place.home, place.command), (NavigationTab::Frames, WorkspaceKind::Think, crate::ui::features::command_palette::CommandId::GoFrames));
    assert_eq!(place_of_tab(NavigationTab::Frames), Some(place));
    assert!(Workspace::builtin(WorkspaceKind::Think).place_keys().contains(&"frames"));
    assert!(crate::ui::features::command_palette::spec(place.command).is_listed(), "the palette offers Go to Frames");
}
