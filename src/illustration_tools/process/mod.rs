//! Turning downloaded Flow images into pack files (`illustration-process`).
//!
//! Singles come from `inbox/<pack>/<key>.<ext>`, sheets from `inbox/<pack>/<sheet-id>.<ext>`
//! (sliced by `sheets/<pack>/<sheet-id>.json`), where `<ext>` is jpg, jpeg, png or webp; folders
//! starting with `_` are ignored. Each image is keyed, fitted, resized to the stored size and
//! written as WebP with alpha, and `pack.json` is updated. Layers must match their reference
//! render's alpha (IoU) or they are left out, so Classic draws them. Runs are idempotent: an
//! unchanged input is skipped unless `--force`.

pub mod cli;
mod inbox;
mod options;
mod report;
mod sheet;
mod single;

pub use inbox::{find_inbox, inbox_items};
pub use options::{build_context, ProcessOptions};
pub use report::report;
pub use sheet::{cell_problems, process_sheet};
pub use single::{process_keyed, process_single};

use super::keys::{entry_info, EntryInfo};
use super::packfile::PackDir;
use super::paths::join_key;
use super::state::RunState;
use std::collections::HashMap;
use std::path::PathBuf;

/// The outcome of one key (or of a missing sheet).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pass,
    Fail,
    Missing,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Pass => "pass",
            Status::Fail => "fail",
            Status::Missing => "missing",
        }
    }
}

/// What happened to one key: its status, why, and its place in a sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemResult {
    pub key: String,
    pub status: Status,
    pub reasons: Vec<String>,
    /// `row r, cell c` for a sheet cell.
    pub cell: Option<String>,
}

impl ItemResult {
    pub fn new(key: &str, status: Status, reasons: Vec<String>) -> ItemResult {
        ItemResult { key: key.to_string(), status, reasons, cell: None }
    }
}

/// One processing run of a pack.
#[derive(Debug)]
pub struct Context {
    pub pack: String,
    pub pack_dir: PackDir,
    pub state: RunState,
    pub inbox: PathBuf,
    pub refs: PathBuf,
    pub sheets: PathBuf,
    pub work: PathBuf,
    pub assets: PathBuf,
    /// Key → its catalog entry.
    pub entries: HashMap<String, EntryInfo>,
    pub force: bool,
    pub results: Vec<ItemResult>,
}

impl Context {
    /// The catalog entry of `key`, else what its Classic SVG says.
    pub fn entry(&self, key: &str) -> Result<EntryInfo, String> {
        if let Some(info) = self.entries.get(key) {
            return Ok(info.clone());
        }
        if join_key(&self.assets, &format!("{key}.svg")).is_file() {
            return entry_info(key, &self.assets);
        }
        Err(format!("{key}: not a Classic key (no {key}.svg) and not in the catalog"))
    }

    /// Adds `result`; returns its index.
    pub fn push(&mut self, result: ItemResult) -> usize {
        self.results.push(result);
        self.results.len() - 1
    }

    /// `(written, not written)` of this run so far.
    pub fn counts(&self) -> (usize, usize) {
        let passed = self.results.iter().filter(|r| r.status == Status::Pass).count();
        (passed, self.results.len() - passed)
    }
}
