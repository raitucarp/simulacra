//! Fitting a keyed image to its canvas: `trim` crops to the subject and pads it, centred, to
//! the canvas aspect; `canvas` keeps the whole image (centre-cropped to the aspect). Either is
//! then resized to the stored size.

use super::pixels::{bbox, channel, crop};
use super::resample::{resize_rgba, Filter};
use crate::illustration_tools::pystr::round;
use image::RgbaImage;

/// Trim fit: the subject fills this share of the canvas' limiting dimension.
pub const TRIM_FILL: f64 = 0.8;
/// Alpha above this counts as subject for bounding boxes.
pub const ALPHA_SOLID: u8 = 8;

/// `[x0, y0, x1, y1)` of the subject (alpha above [`ALPHA_SOLID`]).
pub fn subject_bbox(image: &RgbaImage) -> Option<[u32; 4]> {
    bbox(&channel(image, 3), ALPHA_SOLID)
}

/// The subject cropped and padded, centred, to the canvas aspect.
pub fn fit_trim(image: &RgbaImage, canvas: [u32; 2], fill: f64) -> Result<RgbaImage, String> {
    let bounds = subject_bbox(image).ok_or("no subject left after keying")?;
    let subject = crop(image, bounds);
    let (sw, sh) = (f64::from(subject.width()), f64::from(subject.height()));
    let aspect = f64::from(canvas[0]) / f64::from(canvas[1]);
    let (out_w, out_h) = if sw / sh > aspect {
        let out_w = sw / fill;
        (out_w, out_w / aspect)
    } else {
        let out_h = sh / fill;
        (out_h * aspect, out_h)
    };
    let mut out = RgbaImage::new(round(out_w).max(1) as u32, round(out_h).max(1) as u32);
    let x = (i64::from(out.width()) - i64::from(subject.width())).div_euclid(2);
    let y = (i64::from(out.height()) - i64::from(subject.height())).div_euclid(2);
    image::imageops::replace(&mut out, &subject, x, y);
    Ok(out)
}

/// The whole image centre-cropped to the canvas aspect (never trimmed to the subject).
pub fn fit_canvas(image: &RgbaImage, canvas: [u32; 2]) -> RgbaImage {
    let aspect = f64::from(canvas[0]) / f64::from(canvas[1]);
    let (width, height) = image.dimensions();
    let have = f64::from(width) / f64::from(height);
    if (have - aspect).abs() < 1e-3 {
        return image.clone();
    }
    if have > aspect {
        let new_w = round(f64::from(height) * aspect) as u32;
        let left = (width.saturating_sub(new_w)) / 2;
        return crop(image, [left, 0, left + new_w, height]);
    }
    let new_h = round(f64::from(width) / aspect) as u32;
    let top = (height.saturating_sub(new_h)) / 2;
    crop(image, [0, top, width, top + new_h])
}

/// A premultiplied Lanczos resize (no dark fringes from transparent pixels).
pub fn resize(image: &RgbaImage, size: [u32; 2]) -> RgbaImage {
    resize_rgba(image, size[0], size[1], Filter::Lanczos)
}

/// `image` fitted (`trim` or `canvas`) to `canvas` and resized to `stored`.
pub fn fit(image: &RgbaImage, mode: &str, canvas: [u32; 2], stored: [u32; 2]) -> Result<RgbaImage, String> {
    let shaped = if mode == "trim" { fit_trim(image, canvas, TRIM_FILL)? } else { fit_canvas(image, canvas) };
    Ok(resize(&shaped, stored))
}
