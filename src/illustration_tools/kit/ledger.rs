//! `kit/<pack>.filed.json`: what `illustration-kit file` filed, and the download time from
//! which files count as new (started when the page is first written).

use crate::illustration_tools::jsonio::{read_json, write_json};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Milliseconds since the Unix epoch of `time`.
pub fn millis(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// One filed download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filed {
    /// Where it was downloaded.
    pub file: String,
    pub job: String,
    /// Where it went.
    pub to: String,
    /// When it was filed (ms).
    pub at: u64,
}

/// The ledger of one pack.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Ledger {
    /// Downloads modified at or after this time (ms) are new.
    pub since: u64,
    #[serde(default)]
    pub filed: Vec<Filed>,
}

impl Ledger {
    /// Where the ledger of `pack` lives.
    pub fn path(kit_dir: &Path, pack: &str) -> PathBuf {
        kit_dir.join(format!("{pack}.filed.json"))
    }

    /// The ledger at `path`, if there is one.
    pub fn load(path: &Path) -> Result<Option<Ledger>, String> {
        read_json(path)
    }

    /// The ledger at `path`, started now when there is none yet (and saved).
    pub fn start(path: &Path) -> Result<Ledger, String> {
        if let Some(ledger) = Ledger::load(path)? {
            return Ok(ledger);
        }
        let ledger = Ledger { since: millis(SystemTime::now()), filed: Vec::new() };
        ledger.save(path)?;
        Ok(ledger)
    }

    /// Records a filed download modified at `modified` (ms); later downloads stay new.
    pub fn record(&mut self, file: &Path, job: &str, to: &Path, modified: u64) {
        self.filed.push(Filed { file: file.display().to_string(), job: job.to_string(), to: to.display().to_string(), at: millis(SystemTime::now()) });
        self.since = self.since.max(modified);
    }

    /// Writes the ledger.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        write_json(path, self)
    }
}
