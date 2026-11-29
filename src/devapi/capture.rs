//! From a rendered frame to a PNG: the device-pixel crop of a logical rectangle, encoding and the
//! SHA-256 that serves as the snapshot's ETag. Pure, so it runs off the UI thread and is tested.

use super::error::{DevError, DevResult};
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder, RgbaImage};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// A rectangle in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogicalRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// A rectangle in device pixels, inside the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// A frame read back on the UI thread, with what to keep of it and what to say about it.
pub struct Capture {
    pub image: RgbaImage,
    pub crop: Option<PixelRect>,
    /// Metadata the snapshot starts with (window, target, scale factor, bounds).
    pub meta: Value,
}

/// The device-pixel rectangle of `rect` grown by `padding` (both logical), at `scale`, clamped
/// to a `frame_width` × `frame_height` frame; `None` when nothing of it is inside.
pub fn device_rect(rect: LogicalRect, padding: f64, scale: f64, frame_width: u32, frame_height: u32) -> Option<PixelRect> {
    let pad = padding.max(0.0);
    let left = ((rect.x - pad) * scale).floor().max(0.0);
    let top = ((rect.y - pad) * scale).floor().max(0.0);
    let right = ((rect.x + rect.width + pad) * scale).ceil().min(f64::from(frame_width));
    let bottom = ((rect.y + rect.height + pad) * scale).ceil().min(f64::from(frame_height));
    if !(right > left && bottom > top) {
        return None;
    }
    Some(PixelRect { x: left as u32, y: top as u32, width: (right - left) as u32, height: (bottom - top) as u32 })
}

/// The kept part of a capture.
pub fn cropped(capture: &Capture) -> RgbaImage {
    match capture.crop {
        Some(rect) => image::imageops::crop_imm(&capture.image, rect.x, rect.y, rect.width, rect.height).to_image(),
        None => capture.image.clone(),
    }
}

/// `image` as a PNG (fast compression: captures are frequent and short-lived).
pub fn encode_png(image: &RgbaImage) -> DevResult<Vec<u8>> {
    let mut png = Vec::new();
    let encoder = PngEncoder::new_with_quality(&mut png, CompressionType::Fast, FilterType::Adaptive);
    encoder
        .write_image(image.as_raw(), image.width(), image.height(), ExtendedColorType::Rgba8)
        .map_err(|err| DevError::internal(format!("PNG encoding failed: {err}")))?;
    Ok(png)
}

/// Lower-case hex SHA-256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    super::token::hex(&Sha256::digest(bytes))
}

/// A fingerprint of a frame's pixels (to tell when the UI stopped changing).
pub fn pixel_fingerprint(image: &RgbaImage) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    image.dimensions().hash(&mut hasher);
    image.as_raw().hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests;
