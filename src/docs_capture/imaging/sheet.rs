//! Contact sheets: pictures tiled under their ids, to review a whole run at a glance.

use super::save_png;
use crate::illustration_tools::qa::label::draw_label;
use image::imageops::{overlay, resize, FilterType};
use image::{Rgba, RgbaImage};
use std::path::{Path, PathBuf};

const COLUMNS: u32 = 2;
const PER_SHEET: usize = 6;
const WIDTH: u32 = 1600;
const LABEL_HEIGHT: u32 = 22;
const MARGIN: u32 = 6;
const BACKDROP: Rgba<u8> = Rgba([128, 128, 128, 255]);
const LABEL: Rgba<u8> = Rgba([250, 250, 250, 255]);

/// Writes `<folder>/sheet-<theme>-NN.png` as pictures come in.
pub struct SheetWriter {
    folder: PathBuf,
    theme: String,
    tiles: Vec<(String, RgbaImage)>,
    pub written: Vec<PathBuf>,
}

impl SheetWriter {
    pub fn new(folder: &Path, theme: &str) -> Self {
        Self { folder: folder.to_path_buf(), theme: theme.to_string(), tiles: Vec::new(), written: Vec::new() }
    }

    /// Adds a picture; a full sheet is written.
    pub fn add(&mut self, id: &str, image: &RgbaImage) -> Result<(), String> {
        self.tiles.push((id.to_string(), thumbnail(image)));
        if self.tiles.len() == PER_SHEET {
            self.flush()?;
        }
        Ok(())
    }

    /// Writes what is left.
    pub fn flush(&mut self) -> Result<(), String> {
        if self.tiles.is_empty() {
            return Ok(());
        }
        let path = self.folder.join(format!("sheet-{}-{:02}.png", self.theme, self.written.len() + 1));
        save_png(&tiled(&std::mem::take(&mut self.tiles)), &path)?;
        self.written.push(path);
        Ok(())
    }
}

/// `image` fitted to a column, never enlarged.
fn thumbnail(image: &RgbaImage) -> RgbaImage {
    let cell = WIDTH / COLUMNS - 2 * MARGIN;
    if image.width() <= cell {
        return image.clone();
    }
    let height = (u64::from(image.height()) * u64::from(cell) / u64::from(image.width())).max(1) as u32;
    resize(image, cell, height, FilterType::CatmullRom)
}

fn tiled(tiles: &[(String, RgbaImage)]) -> RgbaImage {
    let rows: Vec<&[(String, RgbaImage)]> = tiles.chunks(COLUMNS as usize).collect();
    let heights: Vec<u32> = rows.iter().map(|row| row.iter().map(|(_, image)| image.height()).max().unwrap_or(0) + LABEL_HEIGHT + 2 * MARGIN).collect();
    let mut sheet = RgbaImage::from_pixel(WIDTH, heights.iter().sum(), BACKDROP);
    let mut top = 0;
    for (row, height) in rows.iter().zip(&heights) {
        for (column, (id, image)) in row.iter().enumerate() {
            let left = column as u32 * (WIDTH / COLUMNS);
            let strip = RgbaImage::from_pixel(WIDTH / COLUMNS, LABEL_HEIGHT, LABEL);
            overlay(&mut sheet, &strip, i64::from(left), i64::from(top));
            draw_label(&mut sheet, id, (left + MARGIN, top + 3));
            overlay(&mut sheet, image, i64::from(left + MARGIN), i64::from(top + LABEL_HEIGHT + MARGIN));
        }
        top += height;
    }
    sheet
}
