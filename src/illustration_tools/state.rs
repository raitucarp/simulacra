//! What earlier runs of `illustration-process` did, so runs are idempotent and resumable:
//! `out/state/<pack>.json` holds `{"items": {key: {source, status, reasons}}, "sheets": {id:
//! {source, cells: {key: status}}}}` (`source` is the input's sha256, `<sha>#<key>` for a cell).

use super::jsonio::{read_json, write_json};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The last result of one key.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ItemState {
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub reasons: Vec<String>,
}

/// The last run of one sheet.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SheetState {
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub cells: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct StateFile {
    #[serde(default)]
    items: BTreeMap<String, ItemState>,
    #[serde(default)]
    sheets: BTreeMap<String, SheetState>,
}

/// The run state of one pack.
#[derive(Debug, Clone)]
pub struct RunState {
    pub path: PathBuf,
    pub items: BTreeMap<String, ItemState>,
    pub sheets: BTreeMap<String, SheetState>,
}

impl RunState {
    /// The state of `pack` under `work` (empty when there is none yet).
    pub fn open(work: &Path, pack: &str) -> Result<RunState, String> {
        let path = work.join("state").join(format!("{pack}.json"));
        let data: StateFile = read_json(&path)?.unwrap_or_default();
        Ok(RunState { path, items: data.items, sheets: data.sheets })
    }

    /// Records the result of `key` for input `source`.
    pub fn record(&mut self, key: &str, source: &str, status: &str, reasons: &[String]) {
        self.items.insert(key.to_string(), ItemState { source: source.to_string(), status: status.to_string(), reasons: reasons.to_vec() });
    }

    /// Writes the state.
    pub fn save(&self) -> Result<(), String> {
        write_json(&self.path, &StateFile { items: self.items.clone(), sheets: self.sheets.clone() })
    }
}
