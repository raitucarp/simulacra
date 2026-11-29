//! Sheet ids: runs of same-scope, same-canvas sheet entries in catalog order, 4 or 9 per
//! sheet (`empty-01`, `trait-mbti-02`, `layer-portrait-face-01`); a lone last cell is a single.

use super::Entry;
use crate::illustration_tools::keys::is_layered;
use std::collections::HashSet;

/// Journey art comes in families of different canvases.
const JOURNEY_ROOT: &str = "journey/";

/// Cells of a sheet batch.
pub fn sheet_size(batch: &str) -> Option<usize> {
    match batch {
        "sheet2x2" => Some(4),
        "sheet3x3" => Some(9),
        _ => None,
    }
}

/// What a sheet groups by: the layer (`portrait/face`) of a layered key, the family of a
/// Journey key (`journey/badges`, WS4), else its group.
pub fn sheet_scope(key: &str) -> &str {
    if is_layered(key) || key.starts_with(JOURNEY_ROOT) {
        key.rsplit_once('/').map_or(key, |(scope, _)| scope)
    } else {
        key.split('/').next().unwrap_or(key)
    }
}

/// The id prefix of a scope's sheets.
fn sheet_prefix(scope: &str, group: &str, traits: &HashSet<String>) -> String {
    if is_layered(&format!("{scope}/x")) {
        format!("layer-{}", scope.replace(['/', '_'], "-"))
    } else if traits.contains(group) {
        format!("trait-{group}")
    } else {
        scope.replace('/', "-")
    }
}

/// Fills the `sheet` id of every sheet entry (and makes a lone last cell a single).
pub fn assign_sheets(entries: &mut [Entry], traits: &HashSet<String>) {
    let mut runs: Vec<((String, [u32; 2], String), Vec<usize>)> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        if sheet_size(&entry.batch).is_none() {
            continue;
        }
        let run = (sheet_scope(&entry.key).to_string(), entry.canvas, entry.batch.clone());
        match runs.iter_mut().find(|(key, _)| *key == run) {
            Some((_, members)) => members.push(index),
            None => runs.push((run, vec![index])),
        }
    }
    for ((scope, _, batch), members) in runs {
        let size = sheet_size(&batch).unwrap_or(1);
        let prefix = sheet_prefix(&scope, &entries[members[0]].group.clone(), traits);
        for (number, chunk) in members.chunks(size).enumerate() {
            if let [only] = chunk {
                entries[*only].batch = "single".to_string();
                entries[*only].sheet = None;
                continue;
            }
            for &index in chunk {
                entries[index].sheet = Some(format!("{prefix}-{:02}", number + 1));
            }
        }
    }
}
