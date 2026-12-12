//! Staging a restore (sb F2, U-12): an encrypted snapshot or a plain backup is opened beside
//! the vault and checked, every file against its record and the database's integrity, before
//! anything is replaced. A snapshot holds an archive (database and media); one made before
//! media were carried holds the bare database.

use super::snapshot::with_suffix;
use crate::domain::data::snapshot::{open, SnapshotError};
use crate::storage::archive::{is_archive, stage_archive, Progress, StagedArchive};
use crate::storage::db::{verify_database_file, DatabaseSummary};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

/// Suffix of the folder an archive is staged in (beside the staged database name).
const FOLDER_SUFFIX: &str = ".d";

/// A snapshot or backup opened and checked, waiting in `path` for the user's go-ahead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedRestore {
    pub path: PathBuf,
    /// When the snapshot or backup was made (Unix seconds).
    pub created_at: i64,
    pub summary: DatabaseSummary,
    /// The staging folder with the media folders, when it carried them.
    pub files: Option<PathBuf>,
    /// Media files carried (images, files, avatar photos, icons).
    pub media_files: usize,
}

impl StagedRestore {
    fn of_archive(staged: StagedArchive) -> Self {
        let summary = staged.summary;
        Self { path: staged.database, created_at: staged.created_at, summary: summary.database, files: Some(staged.folder), media_files: summary.media_files }
    }

    /// Deletes what was staged (the restore was cancelled, or is done).
    pub fn discard(&self) {
        let _ = std::fs::remove_file(&self.path);
        if let Some(folder) = &self.files {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// Why a snapshot or backup could not be staged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageFailure {
    Snapshot(SnapshotError),
    File(String),
    /// It opened, but is not a sound Simulacra vault (or a file differs from its record).
    NotAVault(String),
}

/// Opens the snapshot `file` with `passphrase` and stages it at `staged` (an archive in the
/// folder beside that name). Nothing else is touched; a failed check removes what was staged.
pub fn open_snapshot(file: &Path, passphrase: &Zeroizing<String>, staged: &Path, progress: &Progress) -> Result<StagedRestore, StageFailure> {
    let bytes = std::fs::read(file).map_err(|err| StageFailure::File(err.to_string()))?;
    let opened = open(&bytes, passphrase).map_err(StageFailure::Snapshot)?;
    if is_archive(&opened.plaintext) {
        let folder = with_suffix(staged, FOLDER_SUFFIX);
        let archive = stage_archive(std::io::Cursor::new(opened.plaintext.as_slice()), &folder, progress).map_err(|err| StageFailure::NotAVault(err.to_string()))?;
        return Ok(StagedRestore { created_at: opened.header.created_at, ..StagedRestore::of_archive(archive) });
    }
    let _ = std::fs::remove_file(staged);
    std::fs::write(staged, opened.plaintext.as_slice()).map_err(|err| StageFailure::File(err.to_string()))?;
    match verify_database_file(staged) {
        Ok(summary) => Ok(StagedRestore { path: staged.to_path_buf(), created_at: opened.header.created_at, summary, files: None, media_files: 0 }),
        Err(err) => {
            let _ = std::fs::remove_file(staged);
            Err(StageFailure::NotAVault(err.to_string()))
        }
    }
}

/// Stages the backup `file` (an archive from "Back up now") in the folder beside `staged`.
pub fn open_backup(file: &Path, staged: &Path, progress: &Progress) -> Result<StagedRestore, StageFailure> {
    let reader = std::fs::File::open(file).map_err(|err| StageFailure::File(err.to_string()))?;
    stage_archive(std::io::BufReader::new(reader), &with_suffix(staged, FOLDER_SUFFIX), progress)
        .map(StagedRestore::of_archive)
        .map_err(|err| StageFailure::NotAVault(err.to_string()))
}
