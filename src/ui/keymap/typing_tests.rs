//! U-27: main-window shortcuts stay out of the writing window, and a plain Ctrl+letter waits
//! while a text field has the cursor (the keys are the field's).

use super::contexts::{is_plain_letter, predicate_of};
use super::*;
use crate::ui::features::composer::COMPOSER_KEY_CONTEXT;
use gpui_kit::{KeyBinding, KeyBindingContextPredicate, KeyContext, Keymap, Keystroke};

/// `secondary-` as this OS writes it (kept for the test run: the kit wants `'static` chords).
fn on_this_os(keys: &str) -> &'static str {
    Box::leak(keys.replace("secondary-", if cfg!(target_os = "macos") { "cmd-" } else { "ctrl-" }).into_boxed_str())
}

/// The main-window shortcuts, bound as `install_keymap` binds them.
fn shell_bindings() -> Vec<(&'static str, Keymap)> {
    SHORTCUTS
        .iter()
        .filter_map(|s| match (s.scope, s.target) {
            (KeyScope::Shell, ShortcutTarget::Command(id)) => {
                let binding = KeyBinding::new(on_this_os(s.keys), RunCommand(id), Some(predicate_of(s)));
                Some((s.keys, Keymap::new(vec![binding])))
            }
            _ => None,
        })
        .collect()
}

/// Whether `keys` runs its shortcut with `contexts` focused.
fn fires(keys: &str, keymap: &Keymap, contexts: &[&str]) -> bool {
    let chord = [Keystroke::parse(on_this_os(keys)).expect("chord")];
    let stack: Vec<KeyContext> = contexts.iter().map(|name| KeyContext::parse(name).expect("context")).collect();
    !keymap.bindings_for_input(&chord, &stack).0.is_empty()
}

#[test]
fn every_binding_predicate_parses() {
    for shortcut in SHORTCUTS {
        assert!(KeyBindingContextPredicate::parse(predicate_of(shortcut)).is_ok(), "{}", shortcut.keys);
    }
}

#[test]
fn a_plain_ctrl_letter_is_one_letter_and_no_other_modifier() {
    for keys in ["secondary-k", "secondary-n", "secondary-p", "secondary-o"] {
        assert!(is_plain_letter(keys), "{keys}");
    }
    for keys in ["secondary-shift-p", "secondary-alt-b", "secondary-1", "secondary-\\", "secondary-,", "f1", "secondary-shift-space"] {
        assert!(!is_plain_letter(keys), "{keys}");
    }
}

#[test]
fn main_window_shortcuts_work_where_nothing_is_typed() {
    for (keys, keymap) in shell_bindings() {
        assert!(fires(keys, &keymap, &[SHELL_KEY_CONTEXT]), "{keys} with only the window focused");
    }
}

#[test]
fn a_plain_ctrl_letter_goes_to_the_text_field() {
    for (keys, keymap) in shell_bindings() {
        let typing = fires(keys, &keymap, &[SHELL_KEY_CONTEXT, "Input"]);
        assert_eq!(typing, !is_plain_letter(keys), "{keys} while typing");
    }
}

#[test]
fn nothing_acts_behind_the_writing_window() {
    for (keys, keymap) in shell_bindings() {
        assert!(!fires(keys, &keymap, &[SHELL_KEY_CONTEXT, COMPOSER_KEY_CONTEXT]), "{keys} in the writing window");
        assert!(!fires(keys, &keymap, &[SHELL_KEY_CONTEXT, COMPOSER_KEY_CONTEXT, "Input"]), "{keys} in a draft");
    }
}

#[test]
fn the_writing_window_keeps_its_own_keys() {
    let submit = SHORTCUTS.iter().find(|s| s.target == ShortcutTarget::SubmitPost).expect("submit");
    assert_eq!(predicate_of(submit), "Input", "Ctrl+Enter still posts from a draft");
}
