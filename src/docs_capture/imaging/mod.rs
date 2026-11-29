//! Pictures: reading captures, cropping, lossless WebP, contact sheets and differences.

mod crop;
mod diff;
mod sheet;

#[cfg(test)]
mod tests;

pub use crop::{changed_area, Area};
pub use diff::{difference, Difference};
pub use sheet::SheetWriter;

use crate::illustration_tools::imaging::encode_webp_lossless;
use image::RgbaImage;
use std::path::Path;

/// The picture in `bytes` (PNG or WebP).
pub fn decode(bytes: &[u8]) -> Result<RgbaImage, String> {
    image::load_from_memory(bytes).map(|image| image.to_rgba8()).map_err(|err| err.to_string())
}

/// The picture at `path`.
pub fn open(path: &Path) -> Result<RgbaImage, String> {
    let bytes = std::fs::read(path).map_err(|err| format!("{}: {err}", path.display()))?;
    decode(&bytes).map_err(|err| format!("{}: {err}", path.display()))
}

/// Writes `bytes` to `path`, creating its folder.
pub fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let fail = |err: std::io::Error| format!("{}: {err}", path.display());
    path.parent().map_or(Ok(()), std::fs::create_dir_all).map_err(fail)?;
    std::fs::write(path, bytes).map_err(fail)
}

/// Saves `image` as a lossless WebP at `path`.
pub fn save_webp(image: &RgbaImage, path: &Path) -> Result<(), String> {
    write(path, &encode_webp_lossless(image)?)
}

/// Saves `image` as a PNG at `path`.
pub fn save_png(image: &RgbaImage, path: &Path) -> Result<(), String> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).map_err(|err| err.to_string())?;
    write(path, bytes.get_ref())
}

/// `area` of `image`.
pub fn cropped(image: &RgbaImage, area: Area) -> RgbaImage {
    image::imageops::crop_imm(image, area.x, area.y, area.width, area.height).to_image()
}
