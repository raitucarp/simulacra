//! Reference sprite sheets: 2×2 or 3×3 cells of one group and canvas on solid `#FF00FF` with
//! magenta gutters, sized to one of Flow's five aspects, with a prompt that names every cell
//! (`illustration-sheets`); `illustration-process --sheet <id>` slices the generated result.

pub mod cli;
mod compose;
pub mod dense;
mod dense_cli;
mod layout;
mod prompt;
mod write;

pub use compose::compose;
pub use layout::{grid_of, layout, layout_shaped, sizes, Plan, Shape, GUTTER_SHARE, LONG_SIDE, SIZES};
pub use prompt::prompt;
pub use write::{sheet_batches, write_sheet, write_sheet_shaped};

use serde::{Deserialize, Serialize};

/// One cell of a sheet: its grid position, the reference `box` (`x, y, w, h`), the `slot` (the
/// box plus half the gutter around it) and the key it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetCell {
    pub row: usize,
    pub col: usize,
    #[serde(rename = "box")]
    pub bbox: [i64; 4],
    pub slot: [i64; 4],
    #[serde(default)]
    pub key: String,
}

/// `sheets/<pack>/<id>.json`: what `illustration-process` slices a downloaded sheet by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetLayout {
    pub id: String,
    pub pack: String,
    /// Rows and columns.
    pub grid: [usize; 2],
    pub size: [u32; 2],
    /// The Flow aspect to pick (`1:1`, `16:9`, `9:16`, `4:3` or `3:4`).
    pub aspect: String,
    pub gutter: i64,
    pub canvas: [u32; 2],
    pub layered: bool,
    pub fit: String,
    pub cells: Vec<SheetCell>,
}

impl SheetLayout {
    /// Reads a sheet's json.
    pub fn load(path: &std::path::Path) -> Result<SheetLayout, String> {
        super::jsonio::read_json(path)?.ok_or_else(|| format!("no {}", path.display()))
    }
}
