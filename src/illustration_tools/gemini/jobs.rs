//! What `illustration-gemini` generates: a sheet (`sheets/<pack>/<id>.{png,txt,json}`, catalog
//! or ad-hoc) or a single key (`refs-magenta/<key>.png` and the catalog's prompt).

use crate::illustration_tools::catalog::Catalog;
use crate::illustration_tools::kit::flow_aspect;
use crate::illustration_tools::paths::join_key;
use crate::illustration_tools::pystr::strip;
use crate::illustration_tools::sheets::SheetLayout;
use std::path::{Path, PathBuf};

/// One generation request.
#[derive(Debug, Clone, PartialEq)]
pub struct ApiJob {
    /// A sheet id or a single key.
    pub id: String,
    pub sheet: bool,
    pub prompt: String,
    /// The reference image sent with the anchor.
    pub reference: PathBuf,
    /// One of Flow's five aspects (the API accepts all five).
    pub aspect: String,
}

/// Where jobs come from.
pub struct JobSources<'a> {
    pub catalog: &'a Catalog,
    pub pack: &'a str,
    /// `sheets/<pack>`.
    pub sheets: &'a Path,
    pub refs_magenta: &'a Path,
}

/// The job of `id`: a composed sheet when `sheets/<pack>/<id>.json` exists, else a catalog key.
pub fn resolve(sources: &JobSources, id: &str) -> Result<ApiJob, String> {
    let layout_path = sources.sheets.join(format!("{id}.json"));
    if layout_path.is_file() {
        let layout = SheetLayout::load(&layout_path)?;
        let text_path = sources.sheets.join(format!("{id}.txt"));
        let prompt = std::fs::read_to_string(&text_path).map_err(|e| format!("{}: {e}", text_path.display()))?;
        return Ok(ApiJob { id: id.to_string(), sheet: true, prompt: strip(&prompt).to_string(), reference: sources.sheets.join(format!("{id}.png")), aspect: layout.aspect });
    }
    let entry = sources.catalog.entries.iter().find(|e| e.key == id).ok_or_else(|| format!("{id}: no sheet {} and no such key in the catalog", layout_path.display()))?;
    if !entry.generate {
        return Err(format!("{id}: intentionally empty, nothing to generate"));
    }
    let prompt = entry.prompts.get(sources.pack).ok_or_else(|| format!("{id}: no {} prompt in the catalog", sources.pack))?;
    let reference = join_key(sources.refs_magenta, &format!("{id}.png"));
    Ok(ApiJob { id: id.to_string(), sheet: false, prompt: prompt.clone(), reference, aspect: flow_aspect(&entry.aspect) })
}
