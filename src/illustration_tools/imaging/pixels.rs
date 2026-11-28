//! Pixel helpers with Pillow's integer semantics: premultiplying, compositing, cropping,
//! bounding boxes and channels.

use image::{GrayImage, Luma, RgbaImage};

/// `a * b / 255`, rounded (Pillow's `MULDIV255`).
fn muldiv255(a: u32, b: u32) -> u8 {
    let tmp = a * b + 128;
    (((tmp >> 8) + tmp) >> 8) as u8
}

/// RGBA → premultiplied RGBa.
pub fn premultiply(image: &RgbaImage) -> RgbaImage {
    let mut out = image.clone();
    for pixel in out.pixels_mut() {
        let alpha = u32::from(pixel[3]);
        for channel in 0..3 {
            pixel[channel] = muldiv255(u32::from(pixel[channel]), alpha);
        }
    }
    out
}

/// Premultiplied RGBa → RGBA (opaque and empty pixels are kept as they are).
pub fn unpremultiply(image: &RgbaImage) -> RgbaImage {
    let mut out = image.clone();
    for pixel in out.pixels_mut() {
        let alpha = u32::from(pixel[3]);
        if alpha == 0 || alpha == 255 {
            continue;
        }
        for channel in 0..3 {
            pixel[channel] = ((255 * u32::from(pixel[channel])) / alpha).min(255) as u8;
        }
    }
    out
}

/// `src` composited over `dst` at (`x`, `y`) (Pillow's `alpha_composite`).
pub fn alpha_composite(dst: &mut RgbaImage, src: &RgbaImage, x: i64, y: i64) {
    for (sx, sy, top) in src.enumerate_pixels() {
        let (dx, dy) = (x + i64::from(sx), y + i64::from(sy));
        if dx < 0 || dy < 0 || dx >= i64::from(dst.width()) || dy >= i64::from(dst.height()) {
            continue;
        }
        let bottom = dst.get_pixel_mut(dx as u32, dy as u32);
        *bottom = image::Rgba(over(top.0, bottom.0));
    }
}

/// One pixel of `top` over `bottom`.
pub fn over(top: [u8; 4], bottom: [u8; 4]) -> [u8; 4] {
    if top[3] == 0 {
        return bottom;
    }
    let shift = |a: u32| ((a >> 8) + a) >> 8;
    let (src_a, dst_a) = (u32::from(top[3]), u32::from(bottom[3]));
    let blend = dst_a * (255 - src_a);
    let out_a255 = src_a * 255 + blend;
    let coef1 = src_a * 255 * 255 * (1 << 7) / out_a255;
    let coef2 = 255 * (1 << 7) - coef1;
    let mix = |s: u8, d: u8| (shift(u32::from(s) * coef1 + u32::from(d) * coef2 + (0x80 << 7)) >> 7) as u8;
    [mix(top[0], bottom[0]), mix(top[1], bottom[1]), mix(top[2], bottom[2]), shift(out_a255 + 0x80) as u8]
}

/// The pixels of `[x0, x1) × [y0, y1)` (clamped to the image).
pub fn crop(image: &RgbaImage, [x0, y0, x1, y1]: [u32; 4]) -> RgbaImage {
    let (x1, y1) = (x1.min(image.width()), y1.min(image.height()));
    let (x0, y0) = (x0.min(x1), y0.min(y1));
    image::imageops::crop_imm(image, x0, y0, x1 - x0, y1 - y0).to_image()
}

/// `[x0, y0, x1, y1)` of the pixels above `threshold`, or `None` when there are none.
pub fn bbox(gray: &GrayImage, threshold: u8) -> Option<[u32; 4]> {
    let mut found: Option<[u32; 4]> = None;
    for (x, y, Luma([value])) in gray.enumerate_pixels() {
        if *value > threshold {
            let b = found.get_or_insert([x, y, x + 1, y + 1]);
            *b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
        }
    }
    found
}

/// Channel `index` of an RGBA image.
pub fn channel(image: &RgbaImage, index: usize) -> GrayImage {
    GrayImage::from_fn(image.width(), image.height(), |x, y| Luma([image.get_pixel(x, y)[index]]))
}

/// `image` with its alpha replaced by `alpha`.
pub fn with_alpha(image: &RgbaImage, alpha: &GrayImage) -> RgbaImage {
    let mut out = image.clone();
    for (pixel, Luma([a])) in out.pixels_mut().zip(alpha.pixels()) {
        pixel[3] = *a;
    }
    out
}

/// A `width` × `height` image of one colour.
pub fn filled(width: u32, height: u32, colour: [u8; 4]) -> RgbaImage {
    RgbaImage::from_pixel(width, height, image::Rgba(colour))
}
