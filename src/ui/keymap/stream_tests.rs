//! P14 (U-23): the stream's keys in the central keymap.

use super::*;
use crate::ui::features::feed::{StreamKey, STREAM_KEY_PREDICATE};
use gpui_kit::{KeyBinding, KeyContext, Keymap, Keystroke};

fn chords_of(key: StreamKey) -> Vec<&'static str> {
    SHORTCUTS.iter().filter(|s| s.target == ShortcutTarget::Stream(key)).map(|s| s.keys).collect()
}

#[test]
fn the_brief_stream_keys_are_bound() {
    assert_eq!(chords_of(StreamKey::Next), ["j", "down"]);
    assert_eq!(chords_of(StreamKey::Previous), ["k", "up"]);
    assert_eq!(chords_of(StreamKey::Open), ["enter"]);
    assert_eq!(chords_of(StreamKey::Reply), ["r"]);
    assert_eq!(chords_of(StreamKey::Like), ["l"]);
    assert_eq!(chords_of(StreamKey::Menu), ["."]);
    assert_eq!(chords_of(StreamKey::Leave), ["tab"]);
    assert_eq!(chords_of(StreamKey::LeaveBack), ["shift-tab"]);
    assert!(SHORTCUTS.iter().filter(|s| matches!(s.target, ShortcutTarget::Stream(_))).all(|s| s.scope == KeyScope::Stream));
}

#[test]
fn stream_keys_are_on_the_sheet_under_posts() {
    let rows = sheet_rows(ShortcutGroup::Posts);
    assert_eq!(rows.len(), 8, "one row per stream key");
    assert_eq!(rows[0].chords, vec!["j", "down"], "aliases merge into one row");
    assert!(ShortcutGroup::ALL.contains(&ShortcutGroup::Posts));
}

/// A text field inside the stream (the closing card's answer, say) gets its letters: the
/// stream's bindings match on the stream itself only, never under an `Input`.
#[test]
fn stream_keys_never_fire_while_a_text_field_has_focus() {
    assert_eq!(context_of(KeyScope::Stream), STREAM_KEY_PREDICATE);
    let next = KeyBinding::new("j", RunCommand(crate::ui::features::command_palette::CommandId::GoTimeline), Some(STREAM_KEY_PREDICATE));
    let keymap = Keymap::new(vec![next]);
    let chord = [Keystroke::parse("j").expect("chord")];
    let context = |name: &str| KeyContext::parse(name).expect("context");
    let (on_stream, _) = keymap.bindings_for_input(&chord, &[context(SHELL_KEY_CONTEXT), context("PostStream")]);
    assert_eq!(on_stream.len(), 1, "the stream answers j");
    let (in_field, _) = keymap.bindings_for_input(&chord, &[context(SHELL_KEY_CONTEXT), context("PostStream"), context("Input")]);
    assert!(in_field.is_empty(), "a focused field keeps j");
    let (elsewhere, _) = keymap.bindings_for_input(&chord, &[context(SHELL_KEY_CONTEXT)]);
    assert!(elsewhere.is_empty(), "j means nothing outside the stream");
}
