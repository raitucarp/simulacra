//! The dense batch plan (`illustration-sheets <pack> --plan dense`): every key still to make,
//! packed into as few generations as fit. Keys that share a canvas, fit and layering (the
//! `--compose` rule) go together in catalog order, across groups: up to 4×4 for non-layered
//! canvases of 160×120 or smaller (5×5 for square ones of 128 or less), 3×3 for everything else; catalog singles stay singles.

use super::SheetLayout;
use crate::illustration_tools::catalog::{Catalog, Entry};
use crate::illustration_tools::process::inbox_items;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// The plan file, `sheets/<pack>/plan-dense.json`.
pub const PLAN_FILE: &str = "plan-dense.json";

/// One planned generation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DenseJob {
    /// The sheet id (`<group>-d<N>-<NN>`) or the single's key.
    pub id: String,
    /// The group of its first key.
    pub group: String,
    /// The most rows and columns (0 for a single).
    pub grid: usize,
    pub keys: Vec<String>,
}

impl DenseJob {
    pub fn is_single(&self) -> bool {
        self.grid == 0
    }
}

/// `sheets/<pack>/plan-dense.json`: the jobs in generation order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DensePlan {
    pub pack: String,
    pub jobs: Vec<DenseJob>,
}

/// The densest grid an entry may share: 5 for small square non-layered canvases (128 or less,
/// stored at 256: a 5×5 cell of a 2K sheet is about 380 px, as the dense pilot chose for small
/// cards), 4 for other small non-layered canvases, else 3.
pub fn dense_grid(entry: &Entry) -> usize {
    let [width, height] = entry.canvas;
    match entry.layered {
        false if width <= 128 && height <= 128 => 5,
        false if width <= 160 && height <= 120 => 4,
        _ => 3,
    }
}

/// Keys whose image is already waiting in `inbox` (`inbox/<pack>`): singles, and the cells of
/// every inbox sheet (by its json in `sheets`, else by the catalog). `_` folders are ignored.
pub fn covered_by_inbox(catalog: &Catalog, inbox: &Path, sheets: &Path) -> HashSet<String> {
    let (singles, sheet_ids) = inbox_items(inbox);
    let mut covered: HashSet<String> = singles.into_iter().collect();
    for id in sheet_ids {
        match SheetLayout::load(&sheets.join(format!("{id}.json"))) {
            Ok(layout) => covered.extend(layout.cells.into_iter().map(|cell| cell.key)),
            Err(_) => covered.extend(catalog.entries.iter().filter(|e| e.sheet.as_deref() == Some(id.as_str())).map(|e| e.key.clone())),
        }
    }
    covered
}

/// The entries still to make: `generate: true`, not `done` (in the inbox or the pack).
pub fn pending<'a>(catalog: &'a Catalog, done: &HashSet<String>) -> Vec<&'a Entry> {
    catalog.entries.iter().filter(|e| e.generate && !done.contains(&e.key)).collect()
}

/// The jobs for `entries` (in catalog order), ordered by their first key's catalog position.
pub fn plan_dense(entries: &[&Entry]) -> Vec<DenseJob> {
    let single = |e: &Entry| DenseJob { id: e.key.clone(), group: e.group.clone(), grid: 0, keys: vec![e.key.clone()] };
    let mut jobs: Vec<(usize, DenseJob)> = Vec::new();
    let mut classes: Vec<(([u32; 2], String, bool), Vec<&Entry>)> = Vec::new();
    for entry in entries {
        if entry.batch == "single" {
            jobs.push((entry.order, single(entry)));
            continue;
        }
        let class = (entry.canvas, entry.fit.clone(), entry.layered);
        match classes.iter_mut().find(|(known, _)| *known == class) {
            Some((_, members)) => members.push(entry),
            None => classes.push((class, vec![entry])),
        }
    }
    let mut numbers: HashMap<(String, usize), usize> = HashMap::new();
    for (_, members) in classes {
        let grid = dense_grid(members[0]);
        for chunk in members.chunks(grid * grid) {
            let first = chunk[0];
            if let [only] = chunk {
                jobs.push((only.order, single(only)));
                continue;
            }
            let number = numbers.entry((first.group.clone(), grid)).or_default();
            *number += 1;
            let id = format!("{}-d{grid}-{:02}", first.group, number);
            jobs.push((first.order, DenseJob { id, group: first.group.clone(), grid, keys: chunk.iter().map(|e| e.key.clone()).collect() }));
        }
    }
    jobs.sort_by_key(|(order, _)| *order);
    jobs.into_iter().map(|(_, job)| job).collect()
}
