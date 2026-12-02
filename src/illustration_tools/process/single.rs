//! One keyed image into the pack: fitted, checked (layers against their reference render) and
//! stored, or left out; and a single from the inbox.

use super::{find_inbox, Context, ItemResult, Status};
use crate::domain::packs::sha256_hex;
use crate::illustration_tools::imaging::{alpha_box_iou, alpha_iou, encode_webp, fit, key_background, open_image};
use crate::illustration_tools::keys::layer_of;
use crate::illustration_tools::paths::join_key;
use image::RgbaImage;
use std::path::Path;

/// Alignment of a layered raster with its reference render: the alpha masks' IoU for the main
/// layers, whose outline stacks with the others, and their boxes' IoU for the details (a
/// redrawn moustache or pair of glasses in the right place and size, however its strokes differ).
const IOU_MAIN: f64 = 0.80;
const IOU_DETAIL: f64 = 0.60;
/// Layers held to the lower bar (the main ones: back, face, hair, outfit, body, aura).
const DETAIL_LAYERS: [&str; 6] = ["eyes", "mouth", "brows", "accessory", "finish", "markings"];

/// Whether `key` is a detail layer (checked by its box).
fn is_detail(key: &str) -> bool {
    layer_of(key).is_some_and(|layer| DETAIL_LAYERS.contains(&layer))
}

/// The IoU a layer needs.
pub fn iou_threshold(key: &str) -> f64 {
    if is_detail(key) {
        IOU_DETAIL
    } else {
        IOU_MAIN
    }
}

/// The sha256 of a file.
pub fn sha256_file(path: &Path) -> Result<String, String> {
    std::fs::read(path).map(|data| sha256_hex(&data)).map_err(|e| format!("{}: {e}", path.display()))
}

/// Why a fitted layer cannot be used: no reference to check, or misaligned.
fn alignment_problems(ctx: &Context, key: &str, shaped: &RgbaImage) -> Vec<String> {
    let ref_path = join_key(&ctx.refs, &format!("{key}.png"));
    if !ref_path.is_file() {
        return vec![format!("no reference render {} to check the layer's alignment", ref_path.display())];
    }
    let iou = match open_image(&ref_path) {
        Ok(reference) if is_detail(key) => alpha_box_iou(shaped, &reference.to_rgba8()),
        Ok(reference) => alpha_iou(shaped, &reference.to_rgba8()),
        Err(err) => return vec![err],
    };
    let limit = iou_threshold(key);
    if iou >= limit {
        Vec::new()
    } else {
        vec![format!("layer misaligned: {} IoU {iou:.2} < {limit:.2} against the reference", if is_detail(key) { "box" } else { "alpha" })]
    }
}

/// Fits, checks and stores one keyed image of `key` from input `source`; the index of its result.
pub fn process_keyed(ctx: &mut Context, key: &str, keyed: &RgbaImage, source: &str) -> Result<usize, String> {
    let info = ctx.entry(key)?;
    let mut reasons = Vec::new();
    let shaped = fit(keyed, &info.fit, info.canvas, info.stored).map_err(|err| reasons.push(err)).ok();
    if let Some(shaped) = shaped.as_ref().filter(|_| info.layered) {
        reasons.extend(alignment_problems(ctx, key, shaped));
    }
    let status = match shaped {
        Some(shaped) if reasons.is_empty() => {
            ctx.pack_dir.put(key, &encode_webp(&shaped)?, info.stored)?;
            Status::Pass
        }
        _ => {
            ctx.pack_dir.drop_key(key);
            Status::Fail
        }
    };
    ctx.state.record(key, source, status.as_str(), &reasons);
    Ok(ctx.push(ItemResult::new(key, status, reasons)))
}

/// Whether `key` was already processed from `source` (its file still matching pack.json).
pub fn is_current(ctx: &Context, key: &str, source: &str) -> bool {
    let Some(previous) = ctx.state.items.get(key).filter(|p| p.source == source) else { return false };
    if previous.status == "fail" {
        return true;
    }
    let path = ctx.pack_dir.file_path(key);
    ctx.pack_dir.coverage.get(key).is_some_and(|entry| sha256_file(&path).is_ok_and(|sha| sha == entry.sha256))
}

/// One single from the inbox (`None` when it is unchanged since the last run).
pub fn process_single(ctx: &mut Context, key: &str) -> Option<usize> {
    let Some(path) = find_inbox(&ctx.inbox, key) else {
        let reason = format!("no inbox image {}.(jpg|jpeg|png|webp)", join_key(&ctx.inbox, key).display());
        return Some(ctx.push(ItemResult::new(key, Status::Missing, vec![reason])));
    };
    let outcome = sha256_file(&path).and_then(|source| {
        if !ctx.force && is_current(ctx, key, &source) {
            return Ok(None);
        }
        let keyed = key_background(&open_image(&path)?);
        process_keyed(ctx, key, &keyed, &source).map(Some)
    });
    outcome.unwrap_or_else(|err| Some(ctx.push(ItemResult::new(key, Status::Fail, vec![err]))))
}
