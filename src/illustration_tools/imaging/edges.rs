//! Colour work at the subject's edge while keying: unmixing from the backdrop, taking the
//! subject's own colour from just inside, and clamping a leftover magenta cast.

use super::blur::gaussian_blur;
use super::pixels::{premultiply, unpremultiply};
use image::{GrayImage, RgbImage, RgbaImage};

/// How far an edge pixel looks inward for the subject's own colour.
const EXTEND_RADIUS: f32 = 3.0;
/// Edge pixels above this alpha take that colour when tinted.
const EXTEND_MIN_ALPHA: f32 = 0.0;
/// Share of solid pixels nearby (of 255) needed to trust the inward colour.
const EXTEND_MIN_WEIGHT: f32 = (0.12 * 255.0) as f32;
/// Magentaness above which an edge pixel counts as tinted by the backdrop.
const TINTED_M: f32 = 4.0;
/// Magentaness (0–255) any edge pixel keeps at most.
pub const SPILL_ALLOWANCE: f32 = 6.0;

/// Three float colour planes.
#[derive(Debug, Clone, PartialEq)]
pub struct Planes {
    pub r: Vec<f32>,
    pub g: Vec<f32>,
    pub b: Vec<f32>,
}

impl Planes {
    /// The channels of `rgb`.
    pub fn of(rgb: &RgbImage) -> Planes {
        let plane = |c: usize| rgb.pixels().map(|p| f32::from(p[c])).collect();
        Planes { r: plane(0), g: plane(1), b: plane(2) }
    }

    pub fn len(&self) -> usize {
        self.r.len()
    }

    pub fn is_empty(&self) -> bool {
        self.r.is_empty()
    }

    /// Each plane mapped through `f(index, value)`.
    fn map(&self, f: impl Fn(usize, f32, usize) -> f32) -> Planes {
        let plane = |values: &[f32], c: usize| values.iter().enumerate().map(|(i, &v)| f(i, v, c)).collect();
        Planes { r: plane(&self.r, 0), g: plane(&self.g, 1), b: plane(&self.b, 2) }
    }

    fn channel(&self, c: usize) -> &[f32] {
        [&self.r, &self.g, &self.b][c]
    }

    /// The solid interior (`inside`, 0–255) keeps exactly the colours it was drawn in.
    pub fn blend_inside(&self, source: &Planes, inside: &[f32]) -> Planes {
        self.map(|i, c, ch| (inside[i] * source.channel(ch)[i] + (255.0 - inside[i]) * c) / 255.0)
    }
}

/// Observed = c·F + (1 − c)·B solved for F, with the coverage c estimated as 1 − m/m_bg.
pub fn unmix(source: &Planes, m: &[f32], bg: [u8; 3], bg_m: f32) -> Planes {
    source.map(|i, c, ch| {
        let share = m[i] / bg_m;
        ((c - share * f32::from(bg[ch])) / (1.0 - share).max(0.02)).clamp(0.0, 255.0)
    })
}

/// Edge pixels tinted by the backdrop take the average colour of the solid subject pixels within
/// a few pixels (where there are enough of them); the others keep their unmixed colour.
pub fn extend_inward(unmixed: Planes, rgb: &RgbImage, solid: &GrayImage, alpha: &[f32], band: &[f32], m: &[f32]) -> Planes {
    let source = RgbaImage::from_fn(rgb.width(), rgb.height(), |x, y| {
        let p = rgb.get_pixel(x, y);
        image::Rgba([p[0], p[1], p[2], solid.get_pixel(x, y)[0]])
    });
    let blurred = gaussian_blur(premultiply(&source).as_raw(), rgb.dimensions(), 4, EXTEND_RADIUS);
    let spread = unpremultiply(&RgbaImage::from_raw(rgb.width(), rgb.height(), blurred).unwrap_or_default());
    let raw = spread.as_raw();
    let use_inward = |i: usize| {
        let near = f32::from(raw[i * 4 + 3]) >= EXTEND_MIN_WEIGHT;
        band[i] * f32::from(u8::from(alpha[i] > EXTEND_MIN_ALPHA && m[i] > TINTED_M && near))
    };
    unmixed.map(|i, c, ch| {
        let u = use_inward(i);
        u * f32::from(raw[i * 4 + ch]) + (1.0 - u) * c
    })
}

/// R and B come down to at most G plus a small allowance wherever both exceed it (edge pixels).
pub fn suppress_spill(channels: Planes, band: &[f32]) -> Planes {
    let spill: Vec<f32> = (0..channels.len()).map(|i| (channels.r[i].min(channels.b[i]) - channels.g[i] - SPILL_ALLOWANCE).max(0.0) * band[i]).collect();
    channels.map(|i, c, ch| if ch == 1 { c } else { (c - spill[i]).max(0.0) })
}
