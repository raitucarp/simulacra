//! A sheet's prompt: the pack's sheet template with the grid, the aspect and every cell, row
//! by row (with the sentence the cells share once, when they share one).

use super::Plan;
use crate::illustration_tools::catalog::Entry;
use crate::illustration_tools::pystr::rstrip_chars;
use std::collections::HashSet;

/// Added to a sheet of layers.
pub const LAYER_NOTE: &str = "Every cell is one layer of a stacked avatar: keep every shape exactly where the reference cell has it, same size and outline; paint the recolourable parts in neutral grey #808080 and second colours in pure cyan #00FFFF.";

/// `template` filled for `entries` laid out by `plan`.
pub fn prompt(template: &str, entries: &[Entry], plan: &Plan) -> String {
    let contexts: HashSet<Option<&str>> = entries.iter().map(|e| e.context.as_deref()).collect();
    let shared = if contexts.len() == 1 { contexts.into_iter().next().flatten().filter(|c| !c.is_empty()) } else { None };
    let mut lines: Vec<String> = shared.map(|context| format!("All cells: {}.", rstrip_chars(context, "."))).into_iter().collect();
    for (entry, cell) in entries.iter().zip(&plan.cells) {
        let text = if shared.is_some() { &entry.cell } else { &entry.subject };
        let text = if text.is_empty() { &entry.subject } else { text };
        lines.push(format!("Row {}, cell {}: {text}", cell.row + 1, cell.col + 1));
    }
    if entries.iter().any(|e| e.layered) {
        lines.push(LAYER_NOTE.to_string());
    }
    let values = [("rows", plan.grid[0].to_string()), ("cols", plan.grid[1].to_string()), ("aspect", plan.aspect.clone()), ("cells", lines.join("\n"))];
    crate::illustration_tools::catalog::templates::fill(template, &values)
}
