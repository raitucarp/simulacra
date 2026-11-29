//! The generations of a pack in catalog order (the most visible groups first): one per sheet
//! id and one per single key with `generate: true`, each with its prompt, reference, Flow
//! aspect and whether its image is already in the inbox.

use crate::illustration_tools::catalog::Catalog;
use crate::illustration_tools::paths::join_key;
use crate::illustration_tools::pystr::strip;
use crate::illustration_tools::sheets::SheetLayout;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Flow's five aspects and their width / height.
pub const FLOW_ASPECTS: [(&str, f64); 5] = [("16:9", 16.0 / 9.0), ("4:3", 4.0 / 3.0), ("1:1", 1.0), ("3:4", 3.0 / 4.0), ("9:16", 9.0 / 16.0)];
/// Largest difference between a download's aspect and its job's.
pub const ASPECT_TOLERANCE: f64 = 0.03;

/// One generation in Flow.
#[derive(Debug, Clone, PartialEq)]
pub struct KitJob {
    /// The key of a single, the id of a sheet.
    pub id: String,
    pub sheet: bool,
    pub prompt: String,
    /// The local reference image (`sheets/<pack>/<id>.png` or `refs-magenta/<key>.png`).
    pub reference: PathBuf,
    /// The Flow aspect to pick.
    pub aspect: String,
    /// Whether `inbox/<pack>/<id>.*` exists.
    pub done: bool,
}

/// The closest of Flow's five aspects to `W:H` (the first on a tie).
pub fn flow_aspect(aspect: &str) -> String {
    let ratio = aspect.split_once(':').and_then(|(w, h)| Some(w.trim().parse::<f64>().ok()? / h.trim().parse::<f64>().ok()?)).unwrap_or(1.0);
    let distance = |value: f64| (value / ratio).ln().abs();
    FLOW_ASPECTS.iter().fold(FLOW_ASPECTS[0], |best, &option| if distance(option.1) < distance(best.1) { option } else { best }).0.to_string()
}

/// Whether an image of `width` × `height` has the Flow aspect `aspect` (within 3 %).
pub fn aspect_fits(width: u32, height: u32, aspect: &str) -> bool {
    let Some(&(_, want)) = FLOW_ASPECTS.iter().find(|(label, _)| *label == aspect) else { return false };
    (f64::from(width) / f64::from(height.max(1)) / want - 1.0).abs() <= ASPECT_TOLERANCE
}

/// Whether `inbox/<pack>/<id>.*` exists (`pack_inbox` is `inbox/<pack>`).
pub fn is_done(pack_inbox: &Path, id: &str) -> bool {
    let path = join_key(pack_inbox, id);
    let (Some(folder), Some(stem)) = (path.parent(), path.file_name().map(|n| n.to_string_lossy().into_owned())) else { return false };
    let Ok(entries) = std::fs::read_dir(folder) else { return false };
    entries.flatten().any(|e| e.file_name().to_string_lossy().starts_with(&format!("{stem}.")) && e.path().is_file())
}

/// The Flow asset name of a pack's anchor.
pub fn anchor_asset(pack: &str) -> String {
    format!("anchor-{pack}.jpg")
}

/// The Flow asset name of a job's reference (uploaded once, shared by every pack).
pub fn reference_asset(id: &str) -> String {
    format!("ref-flat-{}.png", id.replace('/', "_"))
}

/// Every job of `pack`: sheets from `sheets` (`sheets/<pack>`), single references from
/// `refs_magenta`, done-ness from `pack_inbox` (`inbox/<pack>`).
pub fn kit_jobs(catalog: &Catalog, pack: &str, sheets: &Path, refs_magenta: &Path, pack_inbox: &Path) -> Result<Vec<KitJob>, String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for entry in catalog.entries.iter().filter(|e| e.generate) {
        if entry.batch == "single" {
            let prompt = entry.prompts.get(pack).ok_or_else(|| format!("{}: no {pack} prompt in the catalog", entry.key))?.clone();
            let reference = join_key(refs_magenta, &format!("{}.png", entry.key));
            out.push(KitJob { id: entry.key.clone(), sheet: false, prompt, reference, aspect: flow_aspect(&entry.aspect), done: is_done(pack_inbox, &entry.key) });
        } else if let Some(sheet) = entry.sheet.as_ref().filter(|s| !s.is_empty() && seen.insert(s.to_string())) {
            let layout = SheetLayout::load(&sheets.join(format!("{sheet}.json"))).map_err(|e| format!("{e} (run illustration-sheets {pack})"))?;
            let text_path = sheets.join(format!("{sheet}.txt"));
            let prompt = std::fs::read_to_string(&text_path).map_err(|e| format!("{}: {e} (run illustration-sheets {pack})", text_path.display()))?;
            let reference = sheets.join(format!("{sheet}.png"));
            out.push(KitJob { id: sheet.clone(), sheet: true, prompt: strip(&prompt).to_string(), reference, aspect: layout.aspect, done: is_done(pack_inbox, sheet) });
        }
    }
    Ok(out)
}
