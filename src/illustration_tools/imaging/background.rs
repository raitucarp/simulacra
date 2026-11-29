//! The backdrop of a generated image: flattening transparency onto magenta, and the (possibly
//! drifted) magenta estimated from the image border.

use super::pixels::{alpha_composite, filled};
use image::{DynamicImage, RgbImage};

/// Pure magenta, the backdrop every generation is asked for.
pub const MAGENTA: [u8; 3] = [255, 0, 255];
/// Magentaness (`min(R, B) - G`) a border pixel needs to count as backdrop.
const MIN_BG_MAGENTANESS: i32 = 96;

/// The RGB pixels of `image`; transparent parts of an image with alpha are put on magenta.
pub fn flatten(image: &DynamicImage) -> RgbImage {
    if image.color().has_alpha() {
        let rgba = image.to_rgba8();
        if rgba.pixels().any(|pixel| pixel[3] < 255) {
            let mut backdrop = filled(rgba.width(), rgba.height(), [MAGENTA[0], MAGENTA[1], MAGENTA[2], 255]);
            alpha_composite(&mut backdrop, &rgba, 0, 0);
            return DynamicImage::ImageRgba8(backdrop).to_rgb8();
        }
    }
    image.to_rgb8()
}

/// Magentaness of an RGB pixel.
pub fn magentaness([r, g, b]: [u8; 3]) -> i32 {
    i32::from(r.min(b)) - i32::from(g)
}

/// The border colour of `rgb` when most of the border is magenta-ish (the per-channel median
/// of those pixels), else pure magenta.
pub fn estimate_background(rgb: &RgbImage) -> [u8; 3] {
    let (width, height) = (rgb.width() as i64, rgb.height() as i64);
    if width == 0 || height == 0 {
        return MAGENTA;
    }
    let step = ((width + height) / 400).max(1) as usize;
    let at = |x: i64, y: i64| rgb.get_pixel(x.clamp(0, width - 1) as u32, y.clamp(0, height - 1) as u32).0;
    let mut samples: Vec<[u8; 3]> = Vec::new();
    for x in (0..width).step_by(step) {
        samples.extend([0, 1, height - 2, height - 1].map(|y| at(x, y)));
    }
    for y in (0..height).step_by(step) {
        samples.extend([0, 1, width - 2, width - 1].map(|x| at(x, y)));
    }
    let magenta: Vec<[u8; 3]> = samples.iter().copied().filter(|&p| magentaness(p) > MIN_BG_MAGENTANESS).collect();
    if magenta.is_empty() || magenta.len() < samples.len() / 4 {
        return MAGENTA;
    }
    let median = |channel: usize| {
        let mut values: Vec<u8> = magenta.iter().map(|p| p[channel]).collect();
        values.sort_unstable();
        values[values.len() / 2]
    };
    [median(0), median(1), median(2)]
}
