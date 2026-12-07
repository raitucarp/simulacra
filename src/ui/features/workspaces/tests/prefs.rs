//! The stored workspaces: round trips, lenient parsing and the pure updates.

use super::super::*;
use crate::ui::features::sidebar_left::SidebarPreference;

/// Prefs touching every field: renamed, new icon, own places and layout, a hidden one and a
/// custom one.
fn customized() -> WorkspacePrefs {
    let prefs = WorkspacePrefs::default()
        .with("think", |ws| {
            ws.name = Some("Ideas".into());
            ws.icon = Some("brain".into());
            ws.default_place = Some("arena".into());
            ws.welcomed = true;
        })
        .with("know", |ws| *ws = ws.with_place_toggled("timeline"))
        .with("map", |ws| ws.layout = LayoutPreset::Full.layout())
        .with("publish", |ws| ws.hidden = true);
    let custom = Workspace { name: Some("Evening".into()), places: Some(vec!["journal".into()]), ..Workspace::builtin(WorkspaceKind::Write) };
    prefs.with_added(custom, Some("write")).0
}

#[test]
fn defaults_list_the_eight_workspaces_in_order_on_write() {
    let prefs = WorkspacePrefs::default();
    let ids: Vec<&str> = prefs.workspaces.iter().map(|ws| ws.id.as_str()).collect();
    assert_eq!(ids, WorkspaceKind::ALL.map(WorkspaceKind::key).to_vec());
    assert_eq!(prefs.current().kind, WorkspaceKind::Write);
    assert!(prefs.workspaces.iter().all(Workspace::is_builtin));
}

#[test]
fn every_workspace_survives_a_round_trip() {
    for prefs in [WorkspacePrefs::default(), customized()] {
        assert_eq!(WorkspacePrefs::from_json(&prefs.to_json()), prefs);
    }
    let prefs = customized();
    assert_eq!(prefs.active, "custom-1", "an added workspace opens");
    assert_eq!(prefs.workspaces[1].id, "custom-1", "beside the one it was added after");
    let think = prefs.get("think").unwrap();
    assert_eq!((display_name(think), workspace_icon(think)), ("Ideas".to_string(), crate::ui::icons::LucideIcon::Brain));
    assert_eq!(prefs.get("know").unwrap().place_keys(), vec!["search", "knowledge", "review", "insights", "timeline"]);
    assert_eq!(prefs.get("map").unwrap().layout.sidebar, Some(SidebarPreference::Auto));
    assert_eq!(think.opening_place(), Some("arena"));
}

#[test]
fn parsing_is_lenient() {
    assert_eq!(WorkspacePrefs::from_json("not json"), WorkspacePrefs::default());
    assert_eq!(WorkspacePrefs::from_json("{}"), WorkspacePrefs::default());
    let raw = r#"{"active":"nowhere","extra":1,"workspaces":[
        {"id":"think","kind":"think","name":"Ideas","colour":"red"},
        {"id":"custom-4","kind":"no_such_kind"},
        {"id":"custom-2","kind":"map","places":["timeline","no_such_place"],"layout":{"right_panel":true,"later":0}},
        42,
        {"id":"write","kind":"think"}
    ]}"#;
    let prefs = WorkspacePrefs::from_json(raw);
    assert_eq!(prefs.workspaces.len(), 9, "the eight built-ins plus the readable custom one");
    assert_eq!(prefs.get("think").and_then(|ws| ws.name.as_deref()), Some("Ideas"));
    assert!(prefs.get("custom-4").is_none(), "an unknown kind is dropped");
    let custom = prefs.get("custom-2").unwrap();
    assert_eq!((custom.place_keys(), custom.layout.right_panel), (vec!["timeline"], Some(true)));
    assert_eq!(prefs.get("write").map(|ws| ws.kind), Some(WorkspaceKind::Write), "a mislabelled built-in comes back as it was");
    assert_eq!(prefs.active, "write", "an unknown active workspace falls back to the first shown (write, put back in its place)");
}

#[test]
fn hiding_and_deleting_keep_a_workspace_to_stand_on() {
    let mut prefs = WorkspacePrefs::default();
    for kind in WorkspaceKind::ALL {
        prefs = prefs.with(kind.key(), |ws| ws.hidden = true);
    }
    assert_eq!(prefs.visible().count(), 1, "the last one stays shown");
    let prefs = customized().with("custom-1", |ws| ws.hidden = true);
    assert_eq!(prefs.active, "write", "hiding the active one moves to the first shown");
    assert_eq!(prefs.with_active("publish").get("publish").map(|ws| ws.hidden), Some(false), "switching shows it again");
    assert_eq!(customized().without("custom-1").workspaces.len(), 8);
    assert_eq!(customized().without("write").workspaces.len(), 9, "built-ins are hidden, never deleted");
}

#[test]
fn places_reset_and_duplicate() {
    let ws = Workspace::builtin(WorkspaceKind::Think).with_place_toggled("arena").with_place_toggled("rules").with_place_toggled("nowhere");
    assert_eq!(ws.place_keys(), vec!["mind_graph", "rules"]);
    let renamed = Workspace { name: Some("Mine".into()), icon: Some("star".into()), hidden: true, ..ws.clone() };
    let reset = renamed.reset();
    assert_eq!((reset.name, reset.icon, reset.places, reset.hidden), (None, None, None, true));
    let (prefs, id) = customized().with_duplicate("think", "Ideas copy".into());
    let copy = prefs.get(&id).unwrap();
    assert_eq!((copy.kind, copy.name.as_deref(), prefs.active.as_str()), (WorkspaceKind::Think, Some("Ideas copy"), id.as_str()));
    assert_eq!(copy.reset().name.as_deref(), Some("Ideas copy"), "a custom one keeps its name");
    assert_eq!(Workspace::builtin(WorkspaceKind::Shape).opening_place(), Some("text_studio"), "Shape opens on the Text studio");
    assert_eq!(LayoutPreset::of(Workspace::builtin(WorkspaceKind::Map).layout), Some(LayoutPreset::Focus));
}
