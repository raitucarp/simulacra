//! Comparing two pictures pixel by pixel.

use image::{Rgba, RgbaImage};

/// Per-channel differences up to this are equal (text antialiasing may wobble).
const TOLERANCE: u8 = 8;
/// Changed pixels are painted in this colour over a faded copy.
const MARK: Rgba<u8> = Rgba([230, 30, 60, 255]);
/// How much of the picture is left in the faded copy, out of 255.
const FADE: u16 = 70;

/// How two pictures differ.
#[derive(Debug, Clone)]
pub struct Difference {
    pub same_size: bool,
    /// Changed pixels, and their share of the picture (1 when the sizes differ).
    pub pixels: u64,
    pub ratio: f64,
    /// The later picture faded, its changed pixels marked.
    pub marked: RgbaImage,
}

impl Difference {
    pub fn is_equal(&self) -> bool {
        self.same_size && self.pixels == 0
    }
}

fn faded(pixel: &Rgba<u8>) -> Rgba<u8> {
    let fade = |channel: u8| ((u16::from(channel) * FADE + 255 * (255 - FADE)) / 255) as u8;
    Rgba([fade(pixel.0[0]), fade(pixel.0[1]), fade(pixel.0[2]), 255])
}

/// The difference between `before` and `after`.
pub fn difference(before: &RgbaImage, after: &RgbaImage) -> Difference {
    let total = u64::from(after.width()) * u64::from(after.height());
    if before.dimensions() != after.dimensions() {
        return Difference { same_size: false, pixels: total, ratio: 1.0, marked: after.clone() };
    }
    let (mut pixels, mut marked) = (0u64, RgbaImage::new(after.width(), after.height()));
    for ((b, a), out) in before.pixels().zip(after.pixels()).zip(marked.pixels_mut()) {
        let changed = b.0.iter().zip(&a.0).any(|(b, a)| b.abs_diff(*a) > TOLERANCE);
        pixels += u64::from(changed);
        *out = if changed { MARK } else { faded(a) };
    }
    Difference { same_size: true, pixels, ratio: pixels as f64 / total.max(1) as f64, marked }
}
