//! Keying the magenta backdrop out to alpha (after the coordinator's Flow prototype).
//!
//! Magentaness `m = max(min(R, B) - G, 0)` is taken relative to the backdrop's own, so a drifted
//! backdrop keys like pure `#FF00FF`. Alpha follows a soft ramp of it (0.35 opaque, 0.75
//! transparent) with interior pixels forced opaque; colours are unmixed from the backdrop, edge
//! pixels tinted by it (anti-aliasing, JPEG 4:2:0 chroma) take the subject's own colour from
//! just inside, any leftover cast is clamped away, and the edge is feathered by 1 px. The maths
//! runs in 32-bit floats with Pillow's 8-bit masks and filters, like the original tooling.

use super::background::{estimate_background, flatten};
use super::blur::{blur_gray, min_filter};
use super::edges::{extend_inward, suppress_spill, unmix, Planes};
use image::{DynamicImage, GrayImage, RgbImage, RgbaImage};

/// Relative magentaness at or below the first is opaque, at or above the second transparent.
pub const RAMP: (f32, f32) = (0.35, 0.75);
/// Ramp alpha from which a pixel may be interior (a soft cast shadow stays below).
const CORE_ALPHA: f32 = 0.6;
/// The edge band: pixels within this distance of a non-opaque pixel.
const EDGE_PX: u32 = 2;
const FEATHER_PX: f32 = 1.0;

/// A float value as an 8-bit level (rounded, clipped), Pillow's `(x + 0.5).convert("L")`.
pub fn to_level(value: f32) -> u8 {
    let value = value + 0.5;
    if value <= 0.0 {
        0
    } else if value >= 255.0 {
        255
    } else {
        value as u8
    }
}

/// A mask of where `flags` holds, eroded by the edge band.
fn eroded(flags: impl Iterator<Item = bool>, (width, height): (u32, u32)) -> GrayImage {
    let mask = GrayImage::from_raw(width, height, flags.map(|on| if on { 255 } else { 0 }).collect()).unwrap_or_default();
    min_filter(&mask, 2 * EDGE_PX + 1)
}

/// `image` with its magenta backdrop removed.
pub fn key_background(image: &DynamicImage) -> RgbaImage {
    key_rgb(&flatten(image), None)
}

/// RGB `rgb` keyed against `background` (estimated from its border when `None`).
pub fn key_rgb(rgb: &RgbImage, background: Option<[u8; 3]>) -> RgbaImage {
    let bg = background.unwrap_or_else(|| estimate_background(rgb));
    let bg_m = (i32::from(bg[0].min(bg[2])) - i32::from(bg[1])).max(1) as f32;
    let source = Planes::of(rgb);
    let m: Vec<f32> = (0..source.len()).map(|i| (source.r[i].min(source.b[i]) - source.g[i]).max(0.0)).collect();
    let (low, high) = RAMP;
    let span = (f64::from(high) - f64::from(low)) as f32;
    let ramp: Vec<f32> = m.iter().map(|&m| 1.0 - ((m / bg_m - low) / span).clamp(0.0, 1.0)).collect();
    let core = eroded(ramp.iter().map(|&a| a >= CORE_ALPHA), rgb.dimensions());
    let alpha: Vec<f32> = ramp.iter().zip(core.as_raw()).map(|(&a, &c)| (f32::from(c) / 255.0).max(a)).collect();
    let solid = eroded(alpha.iter().map(|&a| a >= 0.999), rgb.dimensions());
    let band: Vec<f32> = alpha.iter().zip(solid.as_raw()).map(|(&a, &s)| f32::from(u8::from(a > 0.0)) * (1.0 - f32::from(s) / 255.0)).collect();
    let unmixed = unmix(&source, &m, bg, bg_m);
    let channels = suppress_spill(extend_inward(unmixed, rgb, &solid, &alpha, &band, &m), &band);
    let inside: Vec<f32> = solid.as_raw().iter().map(|&s| f32::from(s)).collect();
    let kept = channels.blend_inside(&source, &inside);
    merge(rgb.dimensions(), &kept, &alpha)
}

/// The keyed RGBA image: the channels as levels and the feathered alpha.
fn merge((width, height): (u32, u32), channels: &Planes, alpha: &[f32]) -> RgbaImage {
    let levels = GrayImage::from_raw(width, height, alpha.iter().map(|&a| to_level(a * 255.0)).collect()).unwrap_or_default();
    let blurred = blur_gray(&levels, FEATHER_PX);
    let mut out = RgbaImage::new(width, height);
    for (i, pixel) in out.pixels_mut().enumerate() {
        let feathered = levels.as_raw()[i].min(blurred.as_raw()[i]);
        pixel.0 = [to_level(channels.r[i]), to_level(channels.g[i]), to_level(channels.b[i]), feathered];
    }
    out
}
