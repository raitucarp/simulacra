//! Moving a redrawn layer onto its reference. The model draws a layer's subject where its
//! reference has it, but often at another size (eyes two or three times too big, a halo too
//! small), so the drawing is scaled uniformly about its own box, until that box's longer side
//! matches the reference box's, and centred on the reference box. Its strokes and proportions
//! stay as drawn; the alignment check then decides whether it fits.

use super::checks::alpha_box;
use super::resample::{resize_rgba, Filter};
use crate::illustration_tools::pystr::round;
use image::RgbaImage;

/// The most a drawing is scaled either way; beyond this it is a different drawing, not a
/// misplaced one.
pub const MAX_SCALE: f64 = 4.0;

/// `[x0, y0, x1, y1]` of `image`'s shape, in pixels of an image of `size`.
fn box_at(image: &RgbaImage, size: (u32, u32)) -> Option<[f64; 4]> {
    let b = alpha_box(image)?;
    let (sx, sy) = (f64::from(size.0) / f64::from(image.width()), f64::from(size.1) / f64::from(image.height()));
    Some([f64::from(b[0]) * sx, f64::from(b[1]) * sy, f64::from(b[2]) * sx, f64::from(b[3]) * sy])
}

/// `image` scaled and moved so its shape sits on `reference`'s shape, at `image`'s size; `None`
/// when either is empty or the scale would pass [`MAX_SCALE`].
pub fn register(image: &RgbaImage, reference: &RgbaImage) -> Option<RgbaImage> {
    let size = image.dimensions();
    let from = box_at(image, size)?;
    let to = box_at(reference, size)?;
    let (fw, fh) = (from[2] - from[0], from[3] - from[1]);
    let (tw, th) = (to[2] - to[0], to[3] - to[1]);
    let scale = if tw >= th { tw / fw } else { th / fh };
    if !(1.0 / MAX_SCALE..=MAX_SCALE).contains(&scale) {
        return None;
    }
    let scaled_size = |side: u32| (round(f64::from(side) * scale) as u32).max(1);
    let scaled = resize_rgba(image, scaled_size(size.0), scaled_size(size.1), Filter::Lanczos);
    // The centre of the drawing's box, scaled, lands on the centre of the reference box.
    let offset = |lo: f64, hi: f64, target_lo: f64, target_hi: f64| round((target_lo + target_hi) / 2.0 - (lo + hi) / 2.0 * scale);
    let mut out = RgbaImage::new(size.0, size.1);
    image::imageops::replace(&mut out, &scaled, offset(from[0], from[2], to[0], to[2]), offset(from[1], from[3], to[1], to[3]));
    Some(out)
}
