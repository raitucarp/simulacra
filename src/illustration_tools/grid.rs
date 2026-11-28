//! Where a generated sprite sheet's cells really are.
//!
//! The model keeps the reference sheet's rows and columns but not its exact spacing: a 3×3 grid
//! that sits in a band of the reference is often spread over the whole canvas, or shifted. The
//! reference layout is only the starting guess. Each boundary between rows (and, within a row,
//! between cells) moves to the nearest empty magenta band of the generated image, so a cell's
//! region runs from gap to gap and a subject is never clipped by where the reference put it.

use super::imaging::pixels::bbox;
use super::imaging::resample::{resize_gray, Filter};
use super::pystr::round;
use super::sheets::SheetCell;
use image::GrayImage;
use std::collections::HashMap;

/// Mean alpha (0–255) at or below which a row or column of pixels counts as empty.
pub const EMPTY: u8 = 3;
/// How far (as a share of the cell size) a boundary may move to reach a gap.
pub const REACH: f64 = 0.45;

/// Mean alpha of every column (`along_x`) or row.
pub fn profile(alpha: &GrayImage, along_x: bool) -> Vec<u8> {
    let (width, height) = alpha.dimensions();
    let line = if along_x { resize_gray(alpha, width, 1, Filter::Box) } else { resize_gray(alpha, 1, height, Filter::Box) };
    line.into_raw()
}

/// Runs `[start, end)` of empty positions.
pub fn gaps(values: &[u8]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, &v) in values.iter().chain([EMPTY + 1].iter()).enumerate() {
        match (v <= EMPTY, start) {
            (true, None) => start = Some(i),
            (false, Some(from)) => {
                out.push((from, i));
                start = None;
            }
            _ => {}
        }
    }
    out
}

/// The inner gaps (not the margins outside the grid).
fn inner_gaps(values: &[u8]) -> Vec<(usize, usize)> {
    gaps(values).into_iter().filter(|&(start, end)| start > 0 && end < values.len()).collect()
}

/// The centre of the widest gap near `expected` (closer and wider wins), else `expected`.
pub fn snap(expected: f64, values: &[u8], reach: f64) -> i64 {
    let mut best: Option<(f64, f64)> = None;
    for (start, end) in inner_gaps(values) {
        let centre = (start + end) as f64 / 2.0;
        let distance = (centre - expected).abs();
        if distance > reach {
            continue;
        }
        let score = (end - start) as f64 - 0.5 * distance;
        if best.is_none_or(|(_, top)| score > top) {
            best = Some((centre, score));
        }
    }
    round(best.map_or(expected, |(centre, _)| centre))
}

/// Centres of the `count` widest inner gaps, left to right.
pub fn widest(values: &[u8], count: usize) -> Vec<i64> {
    let mut inner = inner_gaps(values);
    inner.sort_by_key(|g| std::cmp::Reverse(g.1 - g.0));
    let mut centres: Vec<i64> = inner.into_iter().take(count).map(|(a, b)| round((a + b) as f64 / 2.0)).collect();
    centres.sort_unstable();
    centres
}

/// The linear map from the reference grid's extent `[lo, hi]` to the content's, and its scale.
fn mapper(lo: f64, hi: f64, (c0, c1): (f64, f64)) -> (impl Fn(f64) -> f64, f64) {
    let k = (c1 - c0) / (hi - lo).max(1.0);
    (move |v: f64| c0 + (v - lo) * k, k)
}

/// A cell's reference box scaled to the generated sheet: `(x, y, w, h)`.
type Scaled = (f64, f64, f64, f64);

/// The boundaries between the cells of one row, snapped to the gaps of its profile `xs`.
fn row_edges(row: &[&SheetCell], cols: usize, xs: &[u8], boxes: &HashMap<&str, Scaled>, map_x: &dyn Fn(f64) -> f64, kx: f64) -> Vec<i64> {
    let width = xs.len() as i64;
    if row.len() < cols {
        let found = widest(xs, row.len() - 1);
        if found.len() == row.len() - 1 {
            return std::iter::once(0).chain(found).chain([width]).collect(); // a short row may be centred
        }
    }
    let mut edges = vec![0];
    for pair in row.windows(2) {
        let (a, b) = (boxes[pair[0].key.as_str()], boxes[pair[1].key.as_str()]);
        edges.push(snap(map_x((a.0 + a.2 + b.0) / 2.0), xs, REACH * a.2 * kx).clamp(0, width));
    }
    edges.push(width);
    edges
}

/// Key → `[x0, y0, x1, y1)` of every cell in the generated sheet whose alpha is `alpha`, for
/// reference `cells` (a grid of `cols` columns) scaled by `scale`.
pub fn regions(alpha: &GrayImage, cells: &[SheetCell], cols: usize, (sx, sy): (f64, f64)) -> HashMap<String, [u32; 4]> {
    let (w, h) = alpha.dimensions();
    let content = bbox(alpha, 128).unwrap_or([0, 0, w, h]).map(f64::from);
    let boxes: HashMap<&str, Scaled> = cells.iter().map(|c| (c.key.as_str(), (c.bbox[0] as f64 * sx, c.bbox[1] as f64 * sy, c.bbox[2] as f64 * sx, c.bbox[3] as f64 * sy))).collect();
    let extent = |lo: fn(&Scaled) -> f64, hi: fn(&Scaled) -> f64| (boxes.values().map(lo).fold(f64::INFINITY, f64::min), boxes.values().map(hi).fold(f64::NEG_INFINITY, f64::max));
    let (x_lo, x_hi) = extent(|b| b.0, |b| b.0 + b.2);
    let (y_lo, y_hi) = extent(|b| b.1, |b| b.1 + b.3);
    let (map_x, kx) = mapper(x_lo, x_hi, (content[0], content[2]));
    let (map_y, ky) = mapper(y_lo, y_hi, (content[1], content[3]));
    let mut rows: Vec<usize> = cells.iter().map(|c| c.row).collect();
    rows.sort_unstable();
    rows.dedup();
    let by_row: Vec<Vec<&SheetCell>> = rows.iter().map(|&r| sorted_row(cells, r)).collect();
    let ys = profile(alpha, false);
    let mut tops = vec![0i64];
    for pair in by_row.windows(2) {
        let (a, b) = (boxes[pair[0][0].key.as_str()], boxes[pair[1][0].key.as_str()]);
        tops.push(snap(map_y((a.1 + a.3 + b.1) / 2.0), &ys, REACH * a.3 * ky).clamp(0, i64::from(h)));
    }
    tops.push(i64::from(h));
    let mut out = HashMap::new();
    for (index, row) in by_row.iter().enumerate() {
        let (top, bottom) = (tops[index] as u32, (tops[index + 1] as u32).max(tops[index] as u32));
        let band = image::imageops::crop_imm(alpha, 0, top, w, bottom - top).to_image();
        let edges = row_edges(row, cols, &profile(&band, true), &boxes, &map_x, kx);
        for (i, cell) in row.iter().enumerate() {
            out.insert(cell.key.clone(), [edges[i] as u32, top, edges[i + 1] as u32, bottom]);
        }
    }
    out
}

/// The cells of `row`, left to right.
fn sorted_row(cells: &[SheetCell], row: usize) -> Vec<&SheetCell> {
    let mut found: Vec<&SheetCell> = cells.iter().filter(|c| c.row == row).collect();
    found.sort_by_key(|c| c.col);
    found
}
