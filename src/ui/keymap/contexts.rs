//! Key contexts the keymap binds into, one per [`KeyScope`].

use super::shortcuts::{KeyScope, Shortcut};
use crate::ui::features::feed::STREAM_KEY_PREDICATE;
use crate::ui::features::forge::view::FORGE_KEY_CONTEXT;
use crate::ui::features::review::REVIEW_KEY_CONTEXT;
use crate::ui::features::vault::VAULT_EDITOR_KEY_CONTEXT;

/// Key context of the main window's root element.
pub const SHELL_KEY_CONTEXT: &str = "Shell";
/// Key context of the command palette overlay.
pub const PALETTE_KEY_CONTEXT: &str = "CommandPalette";
/// Key context of the shortcut sheet overlay.
pub const SHEET_KEY_CONTEXT: &str = "ShortcutSheet";
/// Key context of the image lightbox (sb C3).
pub const LIGHTBOX_KEY_CONTEXT: &str = "Lightbox";
/// Main-window shortcuts stay out of the writing window, which has its own context (U-27).
const SHELL_OUTSIDE_COMPOSER: &str = "Shell && !Composer";
/// A plain Ctrl+letter also waits while a text field has the cursor: the keys are the field's.
const SHELL_NOT_TYPING: &str = "Shell && !Composer && !Input";
/// The chord prefix of Ctrl (Cmd on macOS).
const SECONDARY: &str = "secondary-";
/// The kit's text field context.
const INPUT_KEY_CONTEXT: &str = "Input";
/// The palette's search field: deeper than the kit's own `Input` bindings (arrows, Enter,
/// Tab, Escape), so the palette's win while typing.
const PALETTE_INPUT_CONTEXT: &str = "CommandPalette > Input";

/// The key context predicate of `scope`.
pub const fn context_of(scope: KeyScope) -> &'static str {
    match scope {
        KeyScope::Shell => SHELL_KEY_CONTEXT,
        KeyScope::Input => INPUT_KEY_CONTEXT,
        KeyScope::Forge => FORGE_KEY_CONTEXT,
        KeyScope::Palette => PALETTE_INPUT_CONTEXT,
        KeyScope::Sheet => SHEET_KEY_CONTEXT,
        KeyScope::Lightbox => LIGHTBOX_KEY_CONTEXT,
        KeyScope::Review => REVIEW_KEY_CONTEXT,
        KeyScope::VaultEditor => VAULT_EDITOR_KEY_CONTEXT,
        KeyScope::Stream => STREAM_KEY_PREDICATE, // P14
        KeyScope::Reach(scope) => scope.predicate(), // P15
    }
}

/// The predicate `shortcut` is bound under: its scope's context, narrowed for main-window
/// shortcuts so they never act behind the writing window, nor take a plain Ctrl+letter from
/// a text field (U-27).
pub fn predicate_of(shortcut: &Shortcut) -> &'static str {
    match shortcut.scope {
        KeyScope::Shell if is_plain_letter(shortcut.keys) => SHELL_NOT_TYPING,
        KeyScope::Shell => SHELL_OUTSIDE_COMPOSER,
        scope => context_of(scope),
    }
}

/// Whether `keys` is Ctrl (Cmd) with one letter and no other modifier.
pub fn is_plain_letter(keys: &str) -> bool {
    keys.strip_prefix(SECONDARY).is_some_and(|key| key.len() == 1 && key.chars().all(|c| c.is_ascii_alphabetic()))
}
