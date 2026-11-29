//! Connected parts of a keyed image (8-connected, on its alpha box-downscaled to at most 160 px)
//! and the speck removal that keeps every part worth keeping.

use super::pixels::{channel, with_alpha};
use super::resample::{resize_gray, Filter};
use crate::illustration_tools::pystr::round;
use image::{GrayImage, RgbaImage};

/// Longest side of the grid parts are found on.
pub const COMPONENT_GRID: u32 = 160;
/// Parts at least this share of the alpha mass count as a subject.
pub const SPECK_SHARE: f64 = 0.005;
/// Parts at least this share are kept (sparkles, dashes); smaller ones are JPEG noise.
pub const KEEP_SHARE: f64 = 0.0015;
/// Grid alpha above this is solid.
const SOLID: u8 = 64;

/// One connected part: its share of the alpha mass, its box on the grid and whether it
/// touches the image edge.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub mass: f64,
    pub bbox: [u32; 4],
    pub touches: bool,
}

/// The grid size of an image.
fn grid_size(width: u32, height: u32) -> (u32, u32) {
    let scale = (f64::from(COMPONENT_GRID) / f64::from(width.max(height).max(1))).min(1.0);
    ((round(f64::from(width) * scale).max(1)) as u32, (round(f64::from(height) * scale).max(1)) as u32)
}

/// Every part of `image`, largest first.
pub fn components(image: &RgbaImage) -> Vec<Part> {
    let (width, height) = grid_size(image.width(), image.height());
    let small: GrayImage = resize_gray(&channel(image, 3), width, height, Filter::Box);
    let values = small.as_raw();
    let total = values.iter().filter(|&&v| v > SOLID).map(|&v| u64::from(v)).sum::<u64>().max(1) as f64;
    let mut seen = vec![false; values.len()];
    let mut found = Vec::new();
    for start in 0..values.len() {
        if values[start] > SOLID && !seen[start] {
            found.push(flood(start, values, &mut seen, (width as usize, height as usize), total));
        }
    }
    found.sort_by(|a: &Part, b: &Part| b.mass.total_cmp(&a.mass));
    found
}

/// The part holding `start`.
fn flood(start: usize, values: &[u8], seen: &mut [bool], (width, height): (usize, usize), total: f64) -> Part {
    let mut queue = std::collections::VecDeque::from([start]);
    seen[start] = true;
    let (mut mass, mut touches) = (0u64, false);
    let mut bounds = [usize::MAX, usize::MAX, 0, 0];
    while let Some(index) = queue.pop_front() {
        let (x, y) = (index % width, index / width);
        mass += u64::from(values[index]);
        bounds = [bounds[0].min(x), bounds[1].min(y), bounds[2].max(x + 1), bounds[3].max(y + 1)];
        touches |= x == 0 || y == 0 || x == width - 1 || y == height - 1;
        for (dx, dy) in (-1i64..=1).flat_map(|dy| (-1i64..=1).map(move |dx| (dx, dy))) {
            let (nx, ny) = (x as i64 + dx, y as i64 + dy);
            if nx < 0 || ny < 0 || nx >= width as i64 || ny >= height as i64 {
                continue;
            }
            let neighbour = ny as usize * width + nx as usize;
            if values[neighbour] > SOLID && !seen[neighbour] {
                seen[neighbour] = true;
                queue.push_back(neighbour);
            }
        }
    }
    Part { mass: mass as f64 / total, bbox: bounds.map(|v| v as u32), touches }
}

/// Parts large enough to be a subject.
pub fn significant(parts: &[Part]) -> Vec<&Part> {
    parts.iter().filter(|part| part.mass >= SPECK_SHARE).collect()
}

/// Parts worth keeping: everything but noise-sized specks.
pub fn kept(parts: &[Part]) -> Vec<&Part> {
    parts.iter().filter(|part| part.mass >= KEEP_SHARE).collect()
}

/// `image` without stray specks; every kept part stays (a subject may be several separate
/// shapes: sparkles, dashed trails, a key ring beside its key).
pub fn remove_specks(image: &RgbaImage) -> RgbaImage {
    let parts = components(image);
    let keep = kept(&parts);
    if keep.len() == parts.len() {
        return image.clone();
    }
    let (width, height) = image.dimensions();
    let (grid_w, grid_h) = grid_size(width, height);
    let (scale_x, scale_y) = (f64::from(width) / f64::from(grid_w), f64::from(height) / f64::from(grid_h));
    let mut mask = GrayImage::new(width, height);
    for part in keep {
        let [x0, y0, x1, y1] = part.bbox.map(f64::from);
        let clamp = |v: f64, limit: u32| (v as i64).clamp(0, i64::from(limit)) as u32;
        let (left, top, right, bottom) = (clamp((x0 - 1.0) * scale_x, width), clamp((y0 - 1.0) * scale_y, height), clamp((x1 + 1.0) * scale_x, width), clamp((y1 + 1.0) * scale_y, height));
        for y in top..bottom {
            for x in left..right {
                mask.put_pixel(x, y, image::Luma([255]));
            }
        }
    }
    let alpha = GrayImage::from_fn(width, height, |x, y| image::Luma([image.get_pixel(x, y)[3].min(mask.get_pixel(x, y)[0])]));
    with_alpha(image, &alpha)
}
