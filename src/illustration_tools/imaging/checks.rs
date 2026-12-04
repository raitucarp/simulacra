//! Image checks of the pipeline: layer alignment (alpha IoU), alpha coverage, leftover
//! magenta and transparent corners.

use super::fit::ALPHA_SOLID;
use super::pixels::{channel, crop};
use super::resample::{resize_gray, Filter};
use image::{GrayImage, RgbaImage};

/// Distance to pure magenta under which an opaque pixel counts as leftover magenta.
const MAGENTA_DISTANCE: f32 = 100.0;

/// Where the alpha of `image` (resized to `size` first) is at least half.
fn mask(image: &RgbaImage, (width, height): (u32, u32)) -> Vec<bool> {
    let mut alpha = channel(image, 3);
    if alpha.dimensions() != (width, height) {
        alpha = resize_gray(&alpha, width, height, Filter::Bilinear);
    }
    // A translucent layer (a finish, a soft glow) never reaches half opacity: its shape is
    // where it reaches half its own strongest alpha, or its mask would always be empty.
    let strongest = alpha.as_raw().iter().copied().max().unwrap_or(0);
    let cut = if strongest >= 255 / 2 { 128 } else { (strongest / 2).max(1) };
    alpha.as_raw().iter().map(|&a| a >= cut).collect()
}

/// Intersection over union of the two alpha masks, at `image`'s size.
pub fn alpha_iou(image: &RgbaImage, reference: &RgbaImage) -> f64 {
    let (a, b) = (mask(image, image.dimensions()), mask(reference, image.dimensions()));
    let union = a.iter().zip(&b).filter(|(x, y)| **x || **y).count();
    let both = a.iter().zip(&b).filter(|(x, y)| **x && **y).count();
    if union == 0 {
        1.0
    } else {
        both as f64 / union as f64
    }
}

/// Intersection over union of the boxes around the two alpha masks, at `image`'s size: where a
/// part sits and how big it is, whatever its outline (filled or open, thick or thin).
pub fn alpha_box_iou(image: &RgbaImage, reference: &RgbaImage) -> f64 {
    let size = image.dimensions();
    let (Some(a), Some(b)) = (mask_box(&mask(image, size), size.0), mask_box(&mask(reference, size), size.0)) else {
        return 0.0;
    };
    let side = |lo: u32, hi: u32| f64::from(hi.saturating_sub(lo));
    let both = side(a[0].max(b[0]), a[2].min(b[2])) * side(a[1].max(b[1]), a[3].min(b[3]));
    let area = |r: [u32; 4]| side(r[0], r[2]) * side(r[1], r[3]);
    both / (area(a) + area(b) - both).max(1.0)
}

/// `[left, top, right, bottom)` around where `image` is at least half its strongest alpha (the
/// shape the IoU checks compare), or `None` for an empty image.
pub fn alpha_box(image: &RgbaImage) -> Option<[u32; 4]> {
    let size = image.dimensions();
    mask_box(&mask(image, size), size.0)
}

/// `[left, top, right, bottom)` around the set cells of `mask` (rows of `width`).
fn mask_box(mask: &[bool], width: u32) -> Option<[u32; 4]> {
    let at = |i: usize| (i as u32 % width, i as u32 / width);
    let set: Vec<(u32, u32)> = mask.iter().enumerate().filter(|(_, on)| **on).map(|(i, _)| at(i)).collect();
    let xs = set.iter().map(|p| p.0);
    let ys = set.iter().map(|p| p.1);
    Some([xs.clone().min()?, ys.clone().min()?, xs.max()? + 1, ys.max()? + 1])
}

/// Alpha above this counts as solid (it hides what is under it).
pub const ALPHA_OPAQUE: u8 = 230;

/// The share of `image` that is solid, 0–1.
pub fn opaque_share(image: &RgbaImage) -> f64 {
    let solid = image.pixels().filter(|p| p[3] > ALPHA_OPAQUE).count();
    solid as f64 / (f64::from(image.width()) * f64::from(image.height())).max(1.0)
}

/// Mean alpha, 0–1.
pub fn alpha_coverage(image: &RgbaImage) -> f64 {
    let sum: u64 = image.pixels().map(|p| u64::from(p[3])).sum();
    sum as f64 / (255.0 * f64::from(image.width()) * f64::from(image.height())).max(1.0)
}

/// Share of opaque pixels that are still close to magenta.
pub fn magenta_share(image: &RgbaImage) -> f64 {
    let near = |p: &image::Rgba<u8>| {
        let [r, g, b] = [p[0], p[1], p[2]].map(f32::from);
        (r - 255.0) * (r - 255.0) + g * g + (b - 255.0) * (b - 255.0) < MAGENTA_DISTANCE * MAGENTA_DISTANCE
    };
    let opaque = image.pixels().filter(|p| p[3] > 128).count().max(1);
    image.pixels().filter(|p| p[3] > 128 && near(p)).count() as f64 / opaque as f64
}

/// Whether the four `size`-pixel corners have alpha of at most `limit`.
pub fn corners_transparent(image: &RgbaImage, size: u32, limit: u8) -> bool {
    let (w, h) = image.dimensions();
    let (left, top) = (w.saturating_sub(size), h.saturating_sub(size));
    let boxes = [[0, 0, size, size], [left, 0, w, size], [0, top, size, h], [left, top, w, h]];
    boxes.iter().all(|&b| crop(image, b).pixels().all(|p| p[3] <= limit))
}

/// [`corners_transparent`] with the pipeline's 4-pixel corners and solid-alpha limit.
pub fn corners_clear(image: &RgbaImage) -> bool {
    corners_transparent(image, 4, ALPHA_SOLID)
}

/// The alpha of `image` as a grey image.
pub fn alpha_of(image: &RgbaImage) -> GrayImage {
    channel(image, 3)
}
