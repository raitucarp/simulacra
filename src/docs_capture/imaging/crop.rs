//! What changed between two captures of the window: the menu, popover, dialog or toast that
//! opened in between. A dialog's scrim dims everything, so the earlier capture is first scaled
//! by the dimming (the median brightness ratio); what still differs is the new surface.

use image::RgbaImage;

/// Darker pixels say nothing about the dimming.
const LIT: f32 = 24.0;
/// The dimming is at least this strong (a black flash is not a scrim).
const DARKEST: f32 = 0.2;
/// A channel that moved by more than this changed.
const CHANGED: f32 = 26.0;
/// Rows and columns with fewer changed pixels are noise (a caret, an edge).
const RUN: usize = 6;

/// A rectangle in device pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

fn brightness(pixel: &[u8; 4]) -> f32 {
    pixel[..3].iter().map(|channel| f32::from(*channel)).sum::<f32>() / 3.0
}

/// How much of the earlier brightness is left.
fn dimming(before: &RgbaImage, after: &RgbaImage) -> f32 {
    let pairs = before.pixels().zip(after.pixels()).map(|(b, a)| (brightness(&b.0), brightness(&a.0)));
    let mut ratios: Vec<f32> = pairs.filter(|(b, _)| *b > LIT).map(|(b, a)| a / b).collect();
    if ratios.is_empty() {
        return 1.0;
    }
    let middle = ratios.len() / 2;
    let (_, median, _) = ratios.select_nth_unstable_by(middle, f32::total_cmp);
    median.clamp(DARKEST, 1.0)
}

/// The first and last index whose count reaches [`RUN`].
fn span(counts: &[usize]) -> Option<(usize, usize)> {
    let reaches = |count: &usize| *count >= RUN;
    Some((counts.iter().position(reaches)?, counts.iter().rposition(reaches)?))
}

/// The area of `after` that changed since `before`, with `padding` around it; `None` when
/// nothing did, or the sizes differ.
pub fn changed_area(before: &RgbaImage, after: &RgbaImage, padding: u32) -> Option<Area> {
    let (width, height) = after.dimensions();
    if before.dimensions() != (width, height) {
        return None;
    }
    let alpha = dimming(before, after);
    let (mut rows, mut columns) = (vec![0usize; height as usize], vec![0usize; width as usize]);
    for ((x, y, b), a) in before.enumerate_pixels().zip(after.pixels()) {
        let moved = b.0[..3].iter().zip(&a.0[..3]).any(|(b, a)| (f32::from(*a) - f32::from(*b) * alpha).abs() > CHANGED);
        if moved {
            rows[y as usize] += 1;
            columns[x as usize] += 1;
        }
    }
    let ((top, bottom), (left, right)) = (span(&rows)?, span(&columns)?);
    let (x, y) = ((left as u32).saturating_sub(padding), (top as u32).saturating_sub(padding));
    let (right, bottom) = ((right as u32 + 1 + padding).min(width), (bottom as u32 + 1 + padding).min(height));
    Some(Area { x, y, width: right - x, height: bottom - y })
}
