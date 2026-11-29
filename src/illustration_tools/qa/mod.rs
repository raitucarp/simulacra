//! `illustration-process --check`: automated QA of every file of a pack, a QA report, and one
//! contact sheet per group for visual review.
//!
//! Checks per file: it exists and matches its sha256 in `pack.json`; its size is the stored
//! size and its aspect within 2 % of the canvas; trimmed art has transparent corners and an
//! alpha coverage within [0.08, 0.92]; and (like everything) almost no magenta is left. Layers
//! that failed alignment while processing are reported too (they are not in `pack.json`, so
//! Classic draws them).

mod contact;
pub mod label;

use super::imaging::{alpha_coverage, corners_clear, magenta_share, open_image};
use super::jsonio::write_json;
use super::keys::EntryInfo;
use super::process::Context;
use crate::domain::packs::{sha256_hex, PackFile};
use image::RgbaImage;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

const COVERAGE_RANGE: (f64, f64) = (0.08, 0.92);
const MAGENTA_LIMIT: f64 = 0.002;
const ASPECT_TOLERANCE: f64 = 0.02;

/// The QA verdict of one key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Verdict {
    pub status: String,
    pub reasons: Vec<String>,
    /// `classic` for a key left out of the pack (Classic draws it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
}

/// Why the file of one coverage entry fails, if it does.
pub fn file_problems(path: &Path, entry: &PackFile, info: Option<&EntryInfo>) -> Vec<String> {
    let Ok(data) = std::fs::read(path) else { return vec![format!("missing file {}", entry.file)] };
    if sha256_hex(&data) != entry.sha256 {
        return vec!["sha256 does not match pack.json".into()];
    }
    let image = match open_image(path) {
        Ok(image) => image.to_rgba8(),
        Err(err) => return vec![err],
    };
    let mut problems = Vec::new();
    if image.dimensions() != (entry.width, entry.height) {
        problems.push(format!("size {}x{} differs from pack.json {}x{}", image.width(), image.height(), entry.width, entry.height));
    }
    if let Some(info) = info {
        problems.extend(shape_problems(&image, info));
    }
    let share = magenta_share(&image);
    if share > MAGENTA_LIMIT {
        problems.push(format!("leftover magenta: {:.2}% of opaque pixels", share * 100.0));
    }
    problems
}

/// Size, aspect, corners and coverage against the key's canvas.
fn shape_problems(image: &RgbaImage, info: &EntryInfo) -> Vec<String> {
    let mut problems = Vec::new();
    let [sw, sh] = info.stored;
    if image.dimensions() != (sw, sh) {
        problems.push(format!("size {}x{}, expected {sw}x{sh}", image.width(), image.height()));
    }
    let want = f64::from(info.canvas[0]) / f64::from(info.canvas[1]);
    let have = f64::from(image.width()) / f64::from(image.height());
    if (have / want - 1.0).abs() > ASPECT_TOLERANCE {
        problems.push(format!("aspect {have:.3} differs from the canvas {want:.3}"));
    }
    if info.fit == "trim" {
        if !corners_clear(image) {
            problems.push("corners are not transparent".into());
        }
        let coverage = alpha_coverage(image);
        if !(COVERAGE_RANGE.0..=COVERAGE_RANGE.1).contains(&coverage) {
            problems.push(format!("alpha coverage {coverage:.2} outside {}-{}", COVERAGE_RANGE.0, COVERAGE_RANGE.1));
        }
    }
    problems
}

/// Every covered key's verdict (sorted), then the keys left out after failing.
pub fn verdicts(ctx: &Context) -> Vec<(String, Verdict)> {
    let mut report: Vec<(String, Verdict)> = ctx
        .pack_dir
        .coverage
        .iter()
        .map(|(key, entry)| {
            let problems = file_problems(&ctx.pack_dir.root.join(&entry.file), entry, ctx.entry(key).ok().as_ref());
            (key.clone(), Verdict { status: if problems.is_empty() { "pass" } else { "fail" }.into(), reasons: problems, fallback: None })
        })
        .collect();
    for (key, item) in &ctx.state.items {
        if item.status == "fail" && !ctx.pack_dir.coverage.contains_key(key) {
            report.push((key.clone(), Verdict { status: "fail".into(), reasons: item.reasons.clone(), fallback: Some("classic".into()) }));
        }
    }
    report
}

/// QA of `ctx`'s pack: writes `out/qa/<pack>.json` and the contact sheets; true when anything failed.
pub fn check(ctx: &Context) -> Result<bool, String> {
    let report = verdicts(ctx);
    let path = ctx.work.join("qa").join(format!("{}.json", ctx.pack));
    write_json(&path, &report.iter().cloned().collect::<BTreeMap<String, Verdict>>())?;
    let sheets = contact::contact_sheets(ctx, &report)?;
    let failed: Vec<&(String, Verdict)> = report.iter().filter(|(_, verdict)| verdict.status == "fail").collect();
    println!("{} QA: {} pass, {} fail; report {}", ctx.pack, report.len() - failed.len(), failed.len(), path.display());
    for (key, verdict) in &failed {
        println!("  FAIL {key}: {}", verdict.reasons.join("; "));
    }
    for sheet in sheets {
        println!("  contact sheet {}", sheet.display());
    }
    Ok(!failed.is_empty())
}
