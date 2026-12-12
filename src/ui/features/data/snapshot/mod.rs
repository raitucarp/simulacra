//! Encrypted snapshots: the sheet that seals the whole vault with a passphrase (typed twice,
//! with a strength hint and the plain warning that a lost passphrase cannot be recovered),
//! and the restore sheet (pick a snapshot or a backup, verify it, then confirm).

mod create;
mod meter;
mod restore;

pub use create::render_snapshot_sheet;
pub use restore::render_restore_sheet;
pub(crate) use meter::strength_meter; // X3: the composer's lock row

use crate::domain::data::snapshot::Strength;
use gpui_kit::component::input::InputState;
use gpui_kit::Entity;
use std::path::PathBuf;

/// The snapshot sheet's state.
#[derive(Clone)]
pub struct SnapshotDialog {
    pub passphrase: Entity<InputState>,
    pub repeat: Entity<InputState>,
    pub strength: Strength,
    /// Both fields hold the same passphrase.
    pub matches: bool,
    pub long_enough: bool,
    pub busy: bool,
    pub problem: Option<String>,
}

impl SnapshotDialog {
    pub fn new(passphrase: Entity<InputState>, repeat: Entity<InputState>) -> Self {
        Self { passphrase, repeat, strength: Strength::Empty, matches: false, long_enough: false, busy: false, problem: None }
    }

    /// Whether "Create snapshot" may run.
    pub fn ready(&self) -> bool {
        self.matches && self.long_enough && !self.busy
    }

    /// A passphrase was typed (U-04: closing then asks first).
    pub fn has_input(&self) -> bool {
        !matches!(self.strength, Strength::Empty) || self.matches
    }
}

/// Where a restore stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreStep {
    /// Pick a snapshot (and type its passphrase) or a backup.
    Choose,
    /// Decrypted and checked; waiting for the user to confirm the swap.
    Verified { created_at: String, posts: usize, profiles: usize, documents: usize, files: usize },
}

/// The restore sheet's state.
#[derive(Clone)]
pub struct RestoreDialog {
    pub step: RestoreStep,
    pub file: Option<PathBuf>,
    pub passphrase: Entity<InputState>,
    pub busy: bool,
    pub problem: Option<String>,
}

impl RestoreDialog {
    pub fn new(passphrase: Entity<InputState>) -> Self {
        Self { step: RestoreStep::Choose, file: None, passphrase, busy: false, problem: None }
    }

    /// A snapshot file was picked (U-04: closing then asks first).
    pub fn has_input(&self) -> bool {
        self.file.is_some()
    }

    /// The picked file is a backup from "Back up now" (U-12): it opens without a passphrase.
    pub fn is_backup(&self) -> bool {
        self.file.as_ref().and_then(|file| file.extension()).is_some_and(|ext| ext.eq_ignore_ascii_case(crate::storage::archive::BACKUP_EXTENSION))
    }
}
