//! P15 (U-26): the keys of features that used to need a mouse, in the central keymap.

use super::*;
use gpui_kit::{KeyBinding, KeyContext, Keymap, Keystroke};

fn chords(key: ReachKey, scope: ReachScope) -> Vec<&'static str> {
    SHORTCUTS.iter().filter(|s| s.target == ShortcutTarget::Reach(key) && s.scope == KeyScope::Reach(scope)).map(|s| s.keys).collect()
}

#[test]
fn the_brief_keys_are_bound_where_they_belong() {
    assert_eq!(chords(ReachKey::ContextMenu, ReachScope::Anywhere), ["shift-f10", "menu"]);
    assert_eq!(chords(ReachKey::MoveUp, ReachScope::Reorder), ["alt-up"]);
    assert_eq!(chords(ReachKey::MoveDown, ReachScope::Reorder), ["alt-down"]);
    assert_eq!(chords(ReachKey::Mood(Dir::Left), ReachScope::MoodGrid), ["left"]);
    assert_eq!(chords(ReachKey::MoodChoose, ReachScope::MoodGrid), ["enter", "space"]);
    assert_eq!(chords(ReachKey::Graph(Dir::Up), ReachScope::MindGraph), ["up"]);
    assert_eq!(chords(ReachKey::GraphPan(Dir::Up), ReachScope::MindGraph), ["shift-up"]);
    for scope in [ReachScope::Canvas, ReachScope::MindGraph] {
        assert_eq!(chords(ReachKey::ZoomIn, scope), ["secondary-="]);
        assert_eq!(chords(ReachKey::ZoomOut, scope), ["secondary--"]);
        assert_eq!(chords(ReachKey::ZoomReset, scope), ["secondary-0"]);
    }
    assert_eq!(chords(ReachKey::Emoji(Dir::Down), ReachScope::EmojiGrid), ["down"]);
    assert_eq!(chords(ReachKey::EmojiPickFirst, ReachScope::EmojiSearch), ["enter"]);
    assert_eq!(chords(ReachKey::SimilarOpen, ReachScope::Similar), ["enter"]);
}

/// The four arrows of one surface share one row, and a key bound in two places shows once.
#[test]
fn arrow_families_share_a_sheet_row() {
    let pickers = sheet_rows(ShortcutGroup::Pickers);
    let mood = pickers.iter().find(|row| row.target == ShortcutTarget::Reach(ReachKey::Mood(Dir::Left))).expect("a mood row");
    assert_eq!(mood.chords, ["left", "right", "up", "down"]);
    let canvas = sheet_rows(ShortcutGroup::Canvas);
    let zoom = canvas.iter().find(|row| row.target == ShortcutTarget::Reach(ReachKey::ZoomIn)).expect("a zoom row");
    assert_eq!(zoom.chords, ["secondary-="], "Ctrl+= is listed once for the canvas and the graph");
    for group in [ShortcutGroup::Menus, ShortcutGroup::Pickers, ShortcutGroup::Canvas] {
        assert!(ShortcutGroup::ALL.contains(&group));
        assert!(!sheet_rows(group).is_empty());
    }
}

/// Ctrl+0 on the canvas or the graph resets the zoom; elsewhere it still opens the Journey.
#[test]
fn zoom_reset_wins_over_go_to_journey_only_on_the_canvas() {
    let reset = KeyBinding::new("ctrl-0", Reach(ReachKey::ZoomReset), Some(ReachScope::Canvas.predicate()));
    let journey = KeyBinding::new("ctrl-0", RunCommand(crate::ui::features::command_palette::CommandId::GoJourney), Some(SHELL_KEY_CONTEXT));
    let keymap = Keymap::new(vec![journey, reset]);
    let chord = [Keystroke::parse("ctrl-0").expect("chord")];
    let context = |name: &str| KeyContext::parse(name).expect("context");
    let (on_canvas, _) = keymap.bindings_for_input(&chord, &[context(SHELL_KEY_CONTEXT), context(CANVAS_KEY_CONTEXT)]);
    assert!(on_canvas.first().is_some_and(|binding| binding.action().partial_eq(&Reach(ReachKey::ZoomReset))));
    let (elsewhere, _) = keymap.bindings_for_input(&chord, &[context(SHELL_KEY_CONTEXT)]);
    assert_eq!(elsewhere.len(), 1);
    assert!(elsewhere[0].action().partial_eq(&RunCommand(crate::ui::features::command_palette::CommandId::GoJourney)));
}

#[test]
fn the_minus_and_menu_keys_have_caps() {
    assert_eq!(key_caps("secondary--", false), [KeyCap::Ctrl, KeyCap::Char("-".into())]);
    assert_eq!(key_caps("secondary-=", false), [KeyCap::Ctrl, KeyCap::Char("=".into())]);
    assert_eq!(key_caps("menu", false), [KeyCap::Menu]);
    assert_eq!(key_caps("shift-f10", false), [KeyCap::Shift, KeyCap::Char("F10".into())]);
}
