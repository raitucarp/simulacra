//! Contact sheets, `out/contact-<pack>-<group>.png`: each image on a checkerboard, a light and
//! a dark backdrop, its key underneath; failures framed in red and palace rooms marked with
//! their five landmarks.

use super::label::draw_label;
use super::Verdict;
use crate::illustration_tools::imaging::fit::resize;
use crate::illustration_tools::imaging::pixels::{alpha_composite, filled};
use crate::illustration_tools::imaging::{open_image, save_png};
use crate::illustration_tools::keys::group_of;
use crate::illustration_tools::palace::{landmarks_of_key, PALACE_CANVAS};
use crate::illustration_tools::process::Context;
use crate::illustration_tools::pystr::round;
use image::{DynamicImage, Rgba, RgbaImage};
use std::collections::BTreeMap;
use std::path::PathBuf;

const TILE: u32 = 160;
const ITEMS_PER_ROW: u32 = 4;
const LABEL_HEIGHT: u32 = 18;
const PAD: u32 = 8;
const LIGHT: [u8; 4] = [244, 241, 234, 255];
const DARK: [u8; 4] = [29, 34, 48, 255];
const CHECKER: [[u8; 4]; 2] = [[200, 200, 200, 255], [255, 255, 255, 255]];
const FAIL_COLOUR: [u8; 4] = [220, 40, 40, 255];
const MARKER_COLOUR: [u8; 4] = [255, 200, 0, 255];

/// One panel: `image` over a checkerboard (`backdrop` = `None`) or a solid colour.
fn panel(image: &RgbaImage, backdrop: Option<[u8; 4]>, key: &str) -> RgbaImage {
    let (w, h) = image.dimensions();
    let mut out = match backdrop {
        Some(colour) => filled(w, h, colour),
        None => RgbaImage::from_fn(w, h, |x, y| Rgba(CHECKER[usize::from((x / 8 + y / 8) % 2 == 1)])),
    };
    alpha_composite(&mut out, image, 0, 0);
    for &(_, x, y) in landmarks_of_key(key) {
        let (cx, cy) = (f64::from(x) / PALACE_CANVAS.0 * f64::from(w), f64::from(y) / PALACE_CANVAS.1 * f64::from(h));
        ring(&mut out, (cx, cy), 4.0, 2.0, MARKER_COLOUR);
    }
    out
}

/// An ellipse outline of `radius` and `width` around `centre`.
fn ring(image: &mut RgbaImage, (cx, cy): (f64, f64), radius: f64, width: f64, colour: [u8; 4]) {
    let (w, h) = (f64::from(image.width()), f64::from(image.height()));
    for y in (cy - radius).floor().max(0.0) as u32..=((cy + radius).ceil().min(h - 1.0)) as u32 {
        for x in (cx - radius).floor().max(0.0) as u32..=((cx + radius).ceil().min(w - 1.0)) as u32 {
            let d = ((f64::from(x) + 0.5 - cx).powi(2) + (f64::from(y) + 0.5 - cy).powi(2)).sqrt();
            if d <= radius && d > radius - width {
                image.put_pixel(x, y, Rgba(colour));
            }
        }
    }
}

/// A rectangle outline `[x0, y0, x1, y1]` (inclusive) `width` pixels wide, drawn inwards.
fn frame(image: &mut RgbaImage, [x0, y0, x1, y1]: [u32; 4], width: u32, colour: [u8; 4]) {
    for y in y0..=y1.min(image.height() - 1) {
        for x in x0..=x1.min(image.width() - 1) {
            if x < x0 + width || y < y0 + width || x + width > x1 || y + width > y1 {
                image.put_pixel(x, y, Rgba(colour));
            }
        }
    }
}

/// The contact sheet of `keys`.
fn contact_sheet(ctx: &Context, keys: &[&String], failed: &[&String]) -> Result<RgbaImage, String> {
    let (cell_w, cell_h) = (3 * TILE + 4 * PAD, TILE + LABEL_HEIGHT + 2 * PAD);
    let rows = (keys.len() as u32).div_ceil(ITEMS_PER_ROW).max(1);
    let mut sheet = filled(ITEMS_PER_ROW * cell_w, rows * cell_h, [255, 255, 255, 255]);
    for (index, key) in keys.iter().enumerate() {
        let image = open_image(&ctx.pack_dir.root.join(&ctx.pack_dir.coverage[key.as_str()].file))?.to_rgba8();
        let scale = f64::from(TILE) / f64::from(image.width().max(image.height()));
        let size = [round(f64::from(image.width()) * scale).max(1) as u32, round(f64::from(image.height()) * scale).max(1) as u32];
        let thumb = resize(&image, size);
        let (x0, y0) = ((index as u32 % ITEMS_PER_ROW) * cell_w, (index as u32 / ITEMS_PER_ROW) * cell_h);
        for (n, backdrop) in [None, Some(LIGHT), Some(DARK)].into_iter().enumerate() {
            let x = x0 + PAD + n as u32 * (TILE + PAD);
            alpha_composite(&mut sheet, &panel(&thumb, backdrop, key), i64::from(x), i64::from(y0 + PAD));
        }
        if failed.contains(key) {
            frame(&mut sheet, [x0 + 2, y0 + 2, x0 + cell_w - 3, y0 + cell_h - 3], 3, FAIL_COLOUR);
        }
        draw_label(&mut sheet, key, (x0 + PAD, y0 + PAD + TILE + 2));
    }
    Ok(sheet)
}

/// Writes one contact sheet per group of the pack; their paths.
pub fn contact_sheets(ctx: &Context, report: &[(String, Verdict)]) -> Result<Vec<PathBuf>, String> {
    let failed: Vec<&String> = report.iter().filter(|(_, v)| v.status == "fail").map(|(key, _)| key).collect();
    let mut groups: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
    ctx.pack_dir.coverage.keys().for_each(|key| groups.entry(group_of(key)).or_default().push(key));
    let mut written = Vec::new();
    for (group, keys) in groups {
        let path = ctx.work.join(format!("contact-{}-{group}.png", ctx.pack));
        let sheet = contact_sheet(ctx, &keys, &failed)?;
        save_png(&DynamicImage::ImageRgb8(DynamicImage::ImageRgba8(sheet).to_rgb8()), &path)?;
        written.push(path);
    }
    Ok(written)
}
