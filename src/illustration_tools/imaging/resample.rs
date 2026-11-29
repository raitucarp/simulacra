//! Resizing with Pillow's resampling (the same filter windows, fixed-point weights and
//! rounding, horizontal pass then vertical), so masks, profiles and sizes behave like the
//! original tooling. RGBA images are resized premultiplied, as Pillow does.

use super::pixels::{premultiply, unpremultiply};
use image::{GrayImage, RgbaImage};

/// Fixed-point precision of 8-bit weights.
const PRECISION_BITS: u32 = 32 - 8 - 2;

/// A resampling filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    /// Each output pixel averages the input pixels whose centres it covers.
    Box,
    Bilinear,
    Lanczos,
}

impl Filter {
    fn support(self) -> f64 {
        match self {
            Filter::Box => 0.5,
            Filter::Bilinear => 1.0,
            Filter::Lanczos => 3.0,
        }
    }

    fn weight(self, x: f64) -> f64 {
        let sinc = |x: f64| if x == 0.0 { 1.0 } else { (x * std::f64::consts::PI).sin() / (x * std::f64::consts::PI) };
        match self {
            Filter::Box => f64::from(u8::from(x > -0.5 && x <= 0.5)),
            Filter::Bilinear => (1.0 - x.abs()).max(0.0),
            Filter::Lanczos if (-3.0..3.0).contains(&x) => sinc(x) * sinc(x / 3.0),
            Filter::Lanczos => 0.0,
        }
    }
}

/// For each output position: the first input index and the fixed-point weights from there.
fn coefficients(in_size: usize, out_size: usize, filter: Filter) -> Vec<(usize, Vec<i64>)> {
    let scale = in_size as f64 / out_size as f64;
    let filterscale = scale.max(1.0);
    let support = filter.support() * filterscale;
    (0..out_size)
        .map(|xx| {
            let center = (xx as f64 + 0.5) * scale;
            let xmin = ((center - support + 0.5) as i64).max(0) as usize;
            let xmax = (((center + support + 0.5) as i64).min(in_size as i64) as usize).saturating_sub(xmin);
            let weights: Vec<f64> = (0..xmax).map(|x| filter.weight(((x + xmin) as f64 - center + 0.5) / filterscale)).collect();
            let total: f64 = weights.iter().sum();
            let fixed = weights
                .iter()
                .map(|w| {
                    let w = if total != 0.0 { w / total } else { *w };
                    let scaled = w * f64::from(1u32 << PRECISION_BITS);
                    (if w < 0.0 { scaled - 0.5 } else { scaled + 0.5 }) as i64
                })
                .collect();
            (xmin, fixed)
        })
        .collect()
}

/// One pass over interleaved 8-bit data: along rows (`horizontal`) or along columns.
fn pass(data: &[u8], (width, height): (usize, usize), channels: usize, out_len: usize, horizontal: bool, filter: Filter) -> Vec<u8> {
    let (along, across) = if horizontal { (width, height) } else { (height, width) };
    let coeffs = coefficients(along, out_len, filter);
    let (out_w, out_h) = if horizontal { (out_len, height) } else { (width, out_len) };
    let mut out = vec![0u8; out_w * out_h * channels];
    for line in 0..across {
        for (position, (start, weights)) in coeffs.iter().enumerate() {
            for channel in 0..channels {
                let mut sum: i64 = 1 << (PRECISION_BITS - 1);
                for (offset, weight) in weights.iter().enumerate() {
                    let (x, y) = if horizontal { (start + offset, line) } else { (line, start + offset) };
                    sum += i64::from(data[(y * width + x) * channels + channel]) * weight;
                }
                let (x, y) = if horizontal { (position, line) } else { (line, position) };
                out[(y * out_w + x) * channels + channel] = (sum >> PRECISION_BITS).clamp(0, 255) as u8;
            }
        }
    }
    out
}

/// Interleaved 8-bit `data` of `size` with `channels` resized to `out`.
pub fn resize_raw(data: &[u8], size: (u32, u32), channels: usize, out: (u32, u32), filter: Filter) -> Vec<u8> {
    let (mut data, mut width) = (data.to_vec(), size.0 as usize);
    let height = size.1 as usize;
    if out.0 != size.0 {
        data = pass(&data, (width, height), channels, out.0 as usize, true, filter);
        width = out.0 as usize;
    }
    if out.1 != size.1 {
        data = pass(&data, (width, height), channels, out.1 as usize, false, filter);
    }
    data
}

/// A grey image resized to `width` × `height`.
pub fn resize_gray(image: &GrayImage, width: u32, height: u32, filter: Filter) -> GrayImage {
    let data = resize_raw(image.as_raw(), image.dimensions(), 1, (width.max(1), height.max(1)), filter);
    GrayImage::from_raw(width.max(1), height.max(1), data).unwrap_or_default()
}

/// An RGBA image resized premultiplied (no dark fringes from transparent pixels).
pub fn resize_rgba(image: &RgbaImage, width: u32, height: u32, filter: Filter) -> RgbaImage {
    if image.dimensions() == (width, height) {
        return image.clone();
    }
    let data = resize_raw(premultiply(image).as_raw(), image.dimensions(), 4, (width.max(1), height.max(1)), filter);
    unpremultiply(&RgbaImage::from_raw(width.max(1), height.max(1), data).unwrap_or_default())
}
