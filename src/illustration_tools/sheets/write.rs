//! Writing a sheet's `<id>.png`, `<id>.txt` and `<id>.json`, and the sheets of a catalog.

use super::layout::{layout_shaped, Shape};
use super::{compose, prompt, SheetCell, SheetLayout};
use crate::illustration_tools::catalog::{Catalog, Entry, Templates};
use crate::illustration_tools::imaging::save_png;
use crate::illustration_tools::jsonio::{write_json, write_text};
use std::collections::BTreeMap;
use std::path::Path;

/// Sheet id → its entries, in catalog order (only `group`'s and `ids`' when given).
pub fn sheet_batches(catalog: &Catalog, group: Option<&str>, ids: &[String]) -> Vec<(String, Vec<Entry>)> {
    let mut batches: Vec<(String, Vec<Entry>)> = Vec::new();
    for entry in &catalog.entries {
        let Some(sheet) = entry.sheet.as_ref().filter(|s| !s.is_empty()) else { continue };
        if group.is_some_and(|g| !g.is_empty() && entry.group != g) || (!ids.is_empty() && !ids.contains(sheet)) {
            continue;
        }
        match batches.iter_mut().find(|(id, _)| id == sheet) {
            Some((_, members)) => members.push(entry.clone()),
            None => batches.push((sheet.clone(), vec![entry.clone()])),
        }
    }
    batches
}

/// Composes and writes one catalog sheet of `pack` into `out` (2×2 or 3×3 at 2048, by its
/// batch); returns its layout.
pub fn write_sheet(pack: &str, sheet_id: &str, entries: &[Entry], templates: &BTreeMap<String, Templates>, out: &Path, refs: &Path, placeholder: bool) -> Result<SheetLayout, String> {
    let first = entries.first().ok_or_else(|| format!("{sheet_id}: no entries"))?;
    write_sheet_shaped(pack, sheet_id, entries, templates, out, refs, placeholder, Shape::of_batch(&first.batch))
}

/// Composes and writes one sheet of `pack` into `out` laid out in `shape`; returns its layout.
pub fn write_sheet_shaped(pack: &str, sheet_id: &str, entries: &[Entry], templates: &BTreeMap<String, Templates>, out: &Path, refs: &Path, placeholder: bool, shape: Shape) -> Result<SheetLayout, String> {
    let first = entries.first().ok_or_else(|| format!("{sheet_id}: no entries"))?;
    if entries.len() > shape.most * shape.most {
        return Err(format!("{sheet_id}: {} cells do not fit a {most}x{most} grid", entries.len(), most = shape.most));
    }
    let plan = layout_shaped(entries.len(), shape, first.canvas);
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let image = compose(entries, &plan, refs, placeholder)?;
    save_png(&image::DynamicImage::ImageRgb8(image), &out.join(format!("{sheet_id}.png")))?;
    let template = templates.get(pack).map(|t| t.sheet_prompt.as_str()).filter(|t| !t.is_empty()).unwrap_or("{cells}");
    write_text(&out.join(format!("{sheet_id}.txt")), &(prompt(template, entries, &plan) + "\n"))?;
    let cells = entries.iter().zip(&plan.cells).map(|(entry, cell)| SheetCell { key: entry.key.clone(), ..cell.clone() }).collect();
    let data = SheetLayout {
        id: sheet_id.to_string(),
        pack: pack.to_string(),
        grid: plan.grid,
        size: plan.size,
        aspect: plan.aspect.clone(),
        gutter: plan.gutter,
        canvas: first.canvas,
        layered: first.layered,
        fit: first.fit.clone(),
        cells,
    };
    write_json(&out.join(format!("{sheet_id}.json")), &data)?;
    Ok(data)
}
