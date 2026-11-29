//! The reference sheet image: each key's transparent reference render resized into its cell
//! on solid magenta (grey placeholders for missing renders when asked).

use super::Plan;
use crate::illustration_tools::catalog::Entry;
use crate::illustration_tools::imaging::fit::resize;
use crate::illustration_tools::imaging::pixels::{alpha_composite, filled};
use crate::illustration_tools::imaging::{open_image, MAGENTA};
use crate::illustration_tools::paths::join_key;
use image::{RgbImage, RgbaImage};
use std::path::{Path, PathBuf};

const PLACEHOLDER_FILL: [u8; 4] = [128, 128, 128, 255];

/// The reference render of `key`.
fn ref_path(refs: &Path, key: &str) -> PathBuf {
    join_key(refs, &format!("{key}.png"))
}

/// The sheet of `entries` laid out by `plan`; fails naming every missing reference render
/// unless `placeholder` asks for grey boxes instead.
pub fn compose(entries: &[Entry], plan: &Plan, refs: &Path, placeholder: bool) -> Result<RgbImage, String> {
    let missing: Vec<&str> = entries.iter().filter(|e| !ref_path(refs, &e.key).is_file()).map(|e| e.key.as_str()).collect();
    if !missing.is_empty() && !placeholder {
        return Err(format!("missing reference renders (run the illustration-refs bin): {}", missing.join(", ")));
    }
    let mut sheet = filled(plan.size[0], plan.size[1], [MAGENTA[0], MAGENTA[1], MAGENTA[2], 255]);
    for (entry, cell) in entries.iter().zip(&plan.cells) {
        let [x, y, w, h] = cell.bbox;
        let path = ref_path(refs, &entry.key);
        if path.is_file() {
            let reference = resize(&open_image(&path)?.to_rgba8(), [w as u32, h as u32]);
            alpha_composite(&mut sheet, &reference, x, y);
        } else {
            rounded_rect(&mut sheet, [x, y, w, h], (w / 12).max(2), PLACEHOLDER_FILL);
        }
    }
    Ok(image::DynamicImage::ImageRgba8(sheet).to_rgb8())
}

/// Fills a rounded rectangle `[x, y, w, h]` with corner `radius`.
fn rounded_rect(image: &mut RgbaImage, [x, y, w, h]: [i64; 4], radius: i64, colour: [u8; 4]) {
    for py in y.max(0)..(y + h).min(i64::from(image.height())) {
        for px in x.max(0)..(x + w).min(i64::from(image.width())) {
            let dx = (x + radius - px).max(px - (x + w - 1 - radius)).max(0);
            let dy = (y + radius - py).max(py - (y + h - 1 - radius)).max(0);
            if dx * dx + dy * dy <= radius * radius {
                image.put_pixel(px as u32, py as u32, image::Rgba(colour));
            }
        }
    }
}
