//! The chord shown for a target in menus, the palette and tooltips: its first row in the keymap.

use super::shortcuts::{ShortcutTarget, SHORTCUTS};
use crate::ui::features::command_palette::CommandId;

/// The chord shown for command `id` (its first binding), if it has one.
pub fn shortcut_for(id: CommandId) -> Option<&'static str> {
    chord_for(ShortcutTarget::Command(id))
}
/// The chord shown for `target` (its first binding), if it has one.
pub fn chord_for(target: ShortcutTarget) -> Option<&'static str> {
    SHORTCUTS.iter().find(|shortcut| shortcut.target == target).map(|shortcut| shortcut.keys)
}
