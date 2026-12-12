//! The central keymap: every shortcut as data ([`SHORTCUTS`]), the bindings generated from it
//! ([`install_keymap`]), key-cap display and the "Keyboard shortcuts" sheet.
//!
//! - `shortcuts`: the table, its scopes and targets.
//! - `contexts`: the gpui key context of each scope.
//! - `install`: table to `KeyBinding`s, and the [`RunCommand`] action the shell dispatches.
//! - `display` / `caps`: chord to localized key caps.
//! - `groups` / `sheet`: the shortcut sheet.

mod caps;
mod contexts;
mod display;
mod groups;
mod install;
mod lookup;
mod reach; // P15
mod rows;
mod sheet;
mod shortcuts;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod stream_tests; // P14
#[cfg(test)]
mod typing_tests; // U-27
#[cfg(test)]
mod reach_tests; // P15

pub use caps::{chord_text, render_chord, render_key_cap};
pub use contexts::{context_of, LIGHTBOX_KEY_CONTEXT, PALETTE_KEY_CONTEXT, SHEET_KEY_CONTEXT, SHELL_KEY_CONTEXT};
pub use display::{chord_labels, is_mac, key_caps, KeyCap};
pub use groups::{group_of, target_label, target_label_key, ShortcutGroup};
pub use rows::{sheet_rows, SheetRow};
pub use install::{install_keymap, RunCommand};
pub use sheet::{SheetAction, ShortcutSheet};
pub use lookup::{chord_for, shortcut_for};
pub use reach::{reach_label_key, Dir, Reach, ReachKey, ReachScope, CANVAS_KEY_CONTEXT, EMOJI_GRID_KEY_CONTEXT, EMOJI_SEARCH_KEY_CONTEXT, MIND_GRAPH_KEY_CONTEXT, MOOD_GRID_KEY_CONTEXT, REORDER_KEY_CONTEXT, SIMILAR_KEY_CONTEXT};
pub use shortcuts::{KeyScope, LightboxKey, PaletteKey, ReviewKey, Shortcut, ShortcutTarget, SHORTCUTS};
