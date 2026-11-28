//! The layout of a sheet: its grid, the Flow size that gives the largest cells closest to the
//! grid's own aspect, the gutter and every cell's box and slot (the same arithmetic as the
//! original tooling, so a sheet id always gets the same boxes).

use super::SheetCell;
use crate::illustration_tools::pystr::round;

/// Flow-friendly sheet sizes (label, width, height) at the default long side, preferred first on ties.
pub const SIZES: [(&str, u32, u32); 5] = [("1:1", 2048, 2048), ("16:9", 2048, 1152), ("9:16", 1152, 2048), ("4:3", 2048, 1536), ("3:4", 1536, 2048)];
/// The default long side of a sheet.
pub const LONG_SIDE: u32 = 2048;
/// Gutter as a share of the cell width (of its height for tall cells).
pub const GUTTER_SHARE: f64 = 0.06;
/// Sizes giving cells at least this share of the largest count as equally good.
const SIZE_SLACK: f64 = 0.98;

/// A sheet's grid, size, Flow aspect, gutter and cells (without keys).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub grid: [usize; 2],
    pub size: [u32; 2],
    pub aspect: String,
    pub gutter: i64,
    pub cells: Vec<SheetCell>,
}

/// How dense a sheet is: at most `most` rows or columns, `long_side` pixels on its long side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shape {
    pub most: usize,
    pub long_side: u32,
}

impl Shape {
    /// The shape of a catalog batch: 2×2 or 3×3 at 2048.
    pub fn of_batch(batch: &str) -> Shape {
        Shape { most: if batch == "sheet2x2" { 2 } else { 3 }, long_side: LONG_SIDE }
    }
}

/// Flow's five aspects as sheet sizes with `long_side` pixels on the long side.
pub fn sizes(long_side: u32) -> [(&'static str, u32, u32); 5] {
    SIZES.map(|(label, width, height)| (label, width * long_side / LONG_SIDE, height * long_side / LONG_SIDE))
}

/// `(rows, cols)` of at most `most` × `most` holding `count` cells: fewest empty cells, then the
/// squarest grid, then the wider one (4 cells → 2×2, 5 → 2×3, 3 → 1×3).
pub fn grid_of(count: usize, most: usize) -> (usize, usize) {
    (1..=most)
        .map(|cols| (count.div_ceil(cols), cols))
        .filter(|&(rows, _)| rows <= most)
        .min_by_key(|&(rows, cols)| ((rows * cols) as i64 - count as i64, rows.abs_diff(cols), std::cmp::Reverse(cols)))
        .unwrap_or((1, count.max(1)))
}

/// The largest whole cell width each size allows: `(cell width, label, width, height)`.
fn options(rows: usize, cols: usize, canvas: [u32; 2], k: f64, long_side: u32) -> Vec<(i64, &'static str, u32, u32)> {
    let (cw, ch) = (f64::from(canvas[0]), f64::from(canvas[1]));
    let (rows_f, cols_f) = (rows as f64, cols as f64);
    sizes(long_side)
        .iter()
        .map(|&(label, width, height)| {
            let by_width = f64::from(width) / (cols_f + GUTTER_SHARE * k * (cols_f + 1.0));
            let by_height = f64::from(height) / ((rows as f64 * ch) / cw + GUTTER_SHARE * k * (rows_f + 1.0));
            (by_width.min(by_height).floor() as i64, label, width, height)
        })
        .collect()
}

/// Grid, sheet size and cell boxes for `count` cells of a catalog `batch` of `canvas` aspect.
pub fn layout(count: usize, batch: &str, canvas: [u32; 2]) -> Plan {
    layout_shaped(count, Shape::of_batch(batch), canvas)
}

/// Grid, sheet size and cell boxes for `count` cells of `canvas` aspect in a sheet of `shape`.
pub fn layout_shaped(count: usize, shape: Shape, canvas: [u32; 2]) -> Plan {
    let (rows, cols) = grid_of(count, shape.most);
    let (cw, ch) = (i64::from(canvas[0]), i64::from(canvas[1]));
    let k = (ch as f64 / cw as f64).max(1.0);
    let natural = ((cols as i64 * cw) as f64 / (rows as i64 * ch) as f64).ln();
    let options = options(rows, cols, canvas, k, shape.long_side);
    let largest = options.iter().map(|o| o.0).max().unwrap_or(0);
    let near = options.iter().filter(|o| o.0 as f64 >= SIZE_SLACK * largest as f64);
    let fit = |o: &&(i64, &str, u32, u32)| ((f64::from(o.2) / f64::from(o.3)).ln() - natural).abs();
    let &(cell_w, label, width, height) = near.fold(None, |best: Option<&(i64, &str, u32, u32)>, o| match best {
        Some(b) if fit(&b) <= fit(&o) => Some(b),
        _ => Some(o),
    })
    .unwrap_or(&options[0]);
    let cell_h = round((cell_w * ch) as f64 / cw as f64);
    let gutter = (GUTTER_SHARE * k * cell_w as f64).ceil() as i64;
    let cells = boxes(count, cols, (cell_w, cell_h, gutter), (i64::from(width), i64::from(height)));
    Plan { grid: [rows, cols], size: [width, height], aspect: label.to_string(), gutter, cells }
}

/// Every cell's box and slot, the grid centred on the sheet.
fn boxes(count: usize, cols: usize, (cell_w, cell_h, gutter): (i64, i64, i64), (width, height): (i64, i64)) -> Vec<SheetCell> {
    let rows = count.div_ceil(cols.max(1)) as i64;
    let cols_i = cols as i64;
    let (grid_w, grid_h) = (cols_i * cell_w + (cols_i - 1) * gutter, rows * cell_h + (rows - 1) * gutter);
    let (ox, oy) = ((width - grid_w).div_euclid(2), (height - grid_h).div_euclid(2));
    let half = gutter.div_euclid(2);
    (0..count)
        .map(|index| {
            let (row, col) = (index / cols, index % cols);
            let (x, y) = (ox + col as i64 * (cell_w + gutter), oy + row as i64 * (cell_h + gutter));
            let (left, top) = ((x - half).max(0), (y - half).max(0));
            let slot = [left, top, width.min(x + cell_w + half) - left, height.min(y + cell_h + half) - top];
            SheetCell { row, col, bbox: [x, y, cell_w, cell_h], slot, key: String::new() }
        })
        .collect()
}
