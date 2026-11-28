//! Pillow's `GaussianBlur` (three extended box blurs a side, edges clamped, fixed-point
//! weights) and `MinFilter`, on interleaved 8-bit data.

use image::GrayImage;

/// Box passes per direction.
const PASSES: usize = 3;

/// The box radius of `passes` box blurs that approximate a Gaussian of `radius` (sigma).
fn box_radius(radius: f32, passes: usize) -> f32 {
    let sigma2 = radius * radius / passes as f32;
    let length = (12.0 * f64::from(sigma2) + 1.0).sqrt() as f32;
    let whole = ((f64::from(length) - 1.0) / 2.0).floor() as f32;
    let mut part = (2.0 * whole + 1.0) * (whole * (whole + 1.0) - 3.0 * sigma2);
    part /= 6.0 * (sigma2 - (whole + 1.0) * (whole + 1.0));
    whole + part
}

/// One box blur along the rows of interleaved `data` (a running sum over the clamped window).
fn box_rows(data: &[u8], width: usize, height: usize, channels: usize, radius: f32) -> Vec<u8> {
    let whole = radius as i64;
    let ww = (16_777_216f32 / (radius * 2.0 + 1.0)) as u64;
    let fw = ((1u64 << 24) - (whole as u64 * 2 + 1) * ww) / 2;
    let last = width as i64 - 1;
    let mut out = vec![0u8; data.len()];
    for y in 0..height {
        let row = &data[y * width * channels..(y + 1) * width * channels];
        for c in 0..channels {
            let value = |i: i64| u64::from(row[i.clamp(0, last) as usize * channels + c]);
            let mut acc: u64 = (-whole..=whole).map(value).sum();
            for x in 0..width as i64 {
                if x > 0 {
                    acc = acc + value(x + whole) - value(x - whole - 1);
                }
                let bulk = acc * ww + (value(x - whole - 1) + value(x + whole + 1)) * fw;
                out[(y * width + x as usize) * channels + c] = ((bulk + (1 << 23)) >> 24) as u8;
            }
        }
    }
    out
}

/// `data` (`width` × `height`, `channels` interleaved) with rows and columns swapped.
fn transpose(data: &[u8], width: usize, height: usize, channels: usize) -> Vec<u8> {
    let mut out = vec![0u8; data.len()];
    for y in 0..height {
        for x in 0..width {
            let (from, to) = ((y * width + x) * channels, (x * height + y) * channels);
            out[to..to + channels].copy_from_slice(&data[from..from + channels]);
        }
    }
    out
}

/// Gaussian blur of standard deviation `radius` over interleaved 8-bit data.
pub fn gaussian_blur(data: &[u8], (width, height): (u32, u32), channels: usize, radius: f32) -> Vec<u8> {
    let (width, height) = (width as usize, height as usize);
    if radius == 0.0 || width == 0 || height == 0 {
        return data.to_vec();
    }
    let boxed = box_radius(radius, PASSES);
    let mut out = data.to_vec();
    for _ in 0..PASSES {
        out = box_rows(&out, width, height, channels, boxed);
    }
    let mut turned = transpose(&out, width, height, channels);
    for _ in 0..PASSES {
        turned = box_rows(&turned, height, width, channels, boxed);
    }
    transpose(&turned, height, width, channels)
}

/// A grey image blurred with [`gaussian_blur`].
pub fn blur_gray(image: &GrayImage, radius: f32) -> GrayImage {
    GrayImage::from_raw(image.width(), image.height(), gaussian_blur(image.as_raw(), image.dimensions(), 1, radius)).unwrap_or_default()
}

/// The minimum of each `size` × `size` neighbourhood (edges extended), Pillow's `MinFilter`.
pub fn min_filter(image: &GrayImage, size: u32) -> GrayImage {
    let half = i64::from(size / 2);
    let (width, height) = (i64::from(image.width()), i64::from(image.height()));
    let line_min = |get: &dyn Fn(i64) -> u8, i: i64, len: i64| (i - half..=i + half).map(|j| get(j.clamp(0, len - 1))).min().unwrap_or(0);
    let rows = GrayImage::from_fn(image.width(), image.height(), |x, y| image::Luma([line_min(&|j| image.get_pixel(j as u32, y)[0], i64::from(x), width)]));
    GrayImage::from_fn(image.width(), image.height(), |x, y| image::Luma([line_min(&|j| rows.get_pixel(x, j as u32)[0], i64::from(y), height)]))
}
