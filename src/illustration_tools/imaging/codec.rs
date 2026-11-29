//! Reading and writing images: any format by its content, pack files as lossy WebP with alpha
//! ([`super::webp`]), sheets and contact sheets as PNG.

use image::{DynamicImage, ImageReader};
use std::path::Path;

pub use super::webp::{encode_webp, encode_webp_lossless};

/// The image at `path`, whatever its format (Flow serves JPEG).
pub fn open_image(path: &Path) -> Result<DynamicImage, String> {
    let fail = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let reader = ImageReader::open(path).map_err(|e| fail(&e))?.with_guessed_format().map_err(|e| fail(&e))?;
    reader.decode().map_err(|e| fail(&e))
}

/// Saves `image` as PNG at `path`, creating its folder.
pub fn save_png(image: &DynamicImage, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    image.save_with_format(path, image::ImageFormat::Png).map_err(|e| format!("{}: {e}", path.display()))
}
