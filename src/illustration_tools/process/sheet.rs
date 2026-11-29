//! A generated sprite sheet: sliced by its layout (boxes scaled to whatever size came back),
//! each cell checked and processed like a single.

use super::single::{is_current, process_keyed, sha256_file};
use super::{find_inbox, Context, ItemResult, Status};
use crate::illustration_tools::grid::regions;
use crate::illustration_tools::imaging::checks::alpha_of;
use crate::illustration_tools::imaging::{components, flatten, key_rgb, kept, open_image, remove_specks, significant};
use crate::illustration_tools::paths::join_key;
use crate::illustration_tools::pystr::round;
use crate::illustration_tools::sheets::{SheetCell, SheetLayout};
use crate::illustration_tools::state::SheetState;
use image::{RgbImage, RgbaImage};
use std::collections::HashMap;

/// Largest difference between the download's aspect and the sheet's before a warning.
const SHEET_ASPECT_TOLERANCE: f64 = 0.02;

/// Why a sheet cell cannot be used: empty, or a kept part reaching the edge of its region,
/// where it may cross into a neighbour. A subject may be several separate parts (sparkles,
/// dashed trails, a key ring beside its key), so parts are not counted; the contact sheets
/// catch a cell that holds the wrong subject.
pub fn cell_problems(keyed: &RgbaImage, fit_mode: &str) -> Vec<String> {
    let parts = components(keyed);
    if significant(&parts).is_empty() {
        return vec!["empty cell: no subject".into()];
    }
    if fit_mode == "canvas" {
        return Vec::new(); // layers and rooms may hold several shapes and touch their edges
    }
    if kept(&parts).iter().any(|part| part.touches) {
        return vec!["a part touches the cell edge (it may cross into a neighbour)".into()];
    }
    Vec::new()
}

/// `[x0, y0, x1, y1)` of a reference box scaled by `(sx, sy)`.
fn scaled([x, y, w, h]: [i64; 4], (sx, sy): (f64, f64)) -> [u32; 4] {
    let at = |v: i64, s: f64| round(v as f64 * s).max(0) as u32;
    [at(x, sx), at(y, sy), at(x + w, sx), at(y + h, sy)]
}

/// One cell: layers and rooms are cut at their reference box (their alignment is checked);
/// other cells span the gaps around them in the generated sheet ([`regions`]).
fn process_cell(ctx: &mut Context, sheet: &RgbImage, layout: &SheetLayout, cell: &SheetCell, scale: (f64, f64), source: &str, found: &HashMap<String, [u32; 4]>) -> usize {
    let label = format!("row {}, cell {}", cell.row + 1, cell.col + 1);
    let fit_mode = if layout.fit.is_empty() { ctx.entry(&cell.key).map(|info| info.fit).unwrap_or_default() } else { layout.fit.clone() };
    let region = if fit_mode == "canvas" { scaled(cell.bbox, scale) } else { found.get(&cell.key).copied().unwrap_or_else(|| scaled(cell.bbox, scale)) };
    let [x0, y0, x1, y1] = region;
    let crop = image::imageops::crop_imm(sheet, x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0)).to_image();
    let mut keyed = key_rgb(&crop, None);
    let problems = cell_problems(&keyed, &fit_mode);
    let index = if !problems.is_empty() {
        ctx.pack_dir.drop_key(&cell.key);
        ctx.state.record(&cell.key, source, "fail", &problems);
        ctx.push(ItemResult::new(&cell.key, Status::Fail, problems))
    } else {
        if fit_mode != "canvas" {
            keyed = remove_specks(&keyed);
        }
        process_keyed(ctx, &cell.key, &keyed, source).unwrap_or_else(|err| ctx.push(ItemResult::new(&cell.key, Status::Fail, vec![err])))
    };
    ctx.results[index].cell = Some(label);
    index
}

/// The layout and image of a sheet, or the result saying which is missing.
fn sheet_inputs(ctx: &mut Context, sheet_id: &str) -> Result<(SheetLayout, std::path::PathBuf), usize> {
    let layout_path = ctx.sheets.join(format!("{sheet_id}.json"));
    let missing = |ctx: &mut Context, what: String| ctx.push(ItemResult::new(sheet_id, Status::Missing, vec![format!("no {what}")]));
    if !layout_path.is_file() {
        return Err(missing(ctx, layout_path.display().to_string()));
    }
    let Some(image_path) = find_inbox(&ctx.inbox, sheet_id) else {
        let what = format!("{}.(jpg|jpeg|png|webp)", join_key(&ctx.inbox, sheet_id).display());
        return Err(missing(ctx, what));
    };
    SheetLayout::load(&layout_path).map(|layout| (layout, image_path)).map_err(|err| ctx.push(ItemResult::new(sheet_id, Status::Fail, vec![err])))
}

/// One sheet from the inbox; the indices of its results (none when it is unchanged).
pub fn process_sheet(ctx: &mut Context, sheet_id: &str) -> Vec<usize> {
    let (layout, image_path) = match sheet_inputs(ctx, sheet_id) {
        Ok(inputs) => inputs,
        Err(index) => return vec![index],
    };
    let source = match sha256_file(&image_path) {
        Ok(source) => source,
        Err(err) => return vec![ctx.push(ItemResult::new(sheet_id, Status::Fail, vec![err]))],
    };
    let unchanged = ctx.state.sheets.get(sheet_id).is_some_and(|previous| previous.source == source);
    if !ctx.force && unchanged && layout.cells.iter().all(|c| is_current(ctx, &c.key, &format!("{source}#{}", c.key))) {
        return Vec::new();
    }
    let sheet = match open_image(&image_path) {
        Ok(image) => flatten(&image),
        Err(err) => return vec![ctx.push(ItemResult::new(sheet_id, Status::Fail, vec![err]))],
    };
    let scale = (f64::from(sheet.width()) / f64::from(layout.size[0]), f64::from(sheet.height()) / f64::from(layout.size[1]));
    let found = regions(&alpha_of(&key_rgb(&sheet, None)), &layout.cells, layout.grid[1], scale);
    let indices: Vec<usize> = layout.cells.iter().map(|cell| process_cell(ctx, &sheet, &layout, cell, scale, &format!("{source}#{}", cell.key), &found)).collect();
    if (scale.0 / scale.1 - 1.0).abs() > SHEET_ASPECT_TOLERANCE {
        let warning = format!("warning: the download's aspect differs from the sheet's ({}x{})", sheet.width(), sheet.height());
        for &index in &indices {
            ctx.results[index].reasons.push(warning.clone());
            let key = ctx.results[index].key.clone();
            if let Some(item) = ctx.state.items.get_mut(&key) {
                item.reasons.push(warning.clone());
            }
        }
    }
    let cells = indices.iter().map(|&i| (ctx.results[i].key.clone(), ctx.results[i].status.as_str().to_string())).collect();
    ctx.state.sheets.insert(sheet_id.to_string(), SheetState { source, cells });
    indices
}
