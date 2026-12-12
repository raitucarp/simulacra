//! The rows of the shortcut sheet: one per target, with every chord bound to it.

use super::groups::{group_of, target_label_key, ShortcutGroup};
use super::shortcuts::{ShortcutTarget, SHORTCUTS};

/// One sheet row: a target and every chord bound to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetRow {
    pub target: ShortcutTarget,
    pub chords: Vec<&'static str>,
}

/// Whether two targets share a row: the same target, or two described alike (the four arrows
/// of one surface, P15).
fn same_row(a: ShortcutTarget, b: ShortcutTarget) -> bool {
    a == b || matches!((target_label_key(a), target_label_key(b)), (Some(x), Some(y)) if x == y)
}

/// The rows of `group`, one per target (aliases merged), in keymap order.
pub fn sheet_rows(group: ShortcutGroup) -> Vec<SheetRow> {
    SHORTCUTS.iter().filter(|shortcut| group_of(shortcut.target) == group).fold(Vec::new(), |mut rows: Vec<SheetRow>, shortcut| {
        match rows.iter_mut().find(|row| same_row(row.target, shortcut.target)) {
            Some(row) if row.chords.contains(&shortcut.keys) => {} // one key in two places (zoom)
            Some(row) => row.chords.push(shortcut.keys),
            None => rows.push(SheetRow { target: shortcut.target, chords: vec![shortcut.keys] }),
        }
        rows
    })
}
