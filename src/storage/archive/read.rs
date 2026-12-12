//! Staging an archive for a restore: only the files its manifest names are extracted (and only
//! to the database or the media folders), each checked against its recorded size and SHA-256,
//! then the database's integrity and tables. A failed check removes the staging folder again.

use super::files::target_of;
use super::manifest::{copy_hashing, ArchiveSummary, Manifest, ManifestFile, FORMAT};
use super::progress::Progress;
use super::{io_err, DATABASE_ENTRY, MANIFEST_ENTRY};
use crate::error::{AppError, Result};
use crate::storage::db::verify_database_file;
use std::fs::File;
use std::io::{BufWriter, Read, Seek, Write};
use std::path::{Path, PathBuf};
use zip::ZipArchive;

/// The first bytes of a zip file.
const ZIP_MAGIC: &[u8; 4] = b"PK\x03\x04";

/// An archive extracted and checked, waiting for the user's go-ahead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedArchive {
    /// The staging folder: the database and the media folders inside it.
    pub folder: PathBuf,
    pub database: PathBuf,
    /// When the archive was written (Unix seconds).
    pub created_at: i64,
    pub summary: ArchiveSummary,
}

/// Whether `bytes` begin like an archive (an older snapshot holds the bare database).
pub fn is_archive(bytes: &[u8]) -> bool {
    bytes.starts_with(ZIP_MAGIC)
}

fn mismatch(path: &str) -> AppError {
    AppError::DatabaseError(format!("{path}: not as recorded in the archive"))
}

/// Extracts the archive `reader` into `folder` (emptied first) and checks it.
pub fn stage_archive<R: Read + Seek>(reader: R, folder: &Path, progress: &Progress) -> Result<StagedArchive> {
    let _ = std::fs::remove_dir_all(folder);
    let staged = extract(reader, folder, progress);
    if staged.is_err() {
        let _ = std::fs::remove_dir_all(folder);
    }
    staged
}

fn extract<R: Read + Seek>(reader: R, folder: &Path, progress: &Progress) -> Result<StagedArchive> {
    let mut zip = ZipArchive::new(reader).map_err(io_err)?;
    let manifest: Manifest = serde_json::from_reader(zip.by_name(MANIFEST_ENTRY).map_err(io_err)?).map_err(io_err)?;
    if manifest.format > FORMAT || !manifest.files.iter().any(|file| file.path == DATABASE_ENTRY) {
        return Err(AppError::DatabaseError(MANIFEST_ENTRY.into()));
    }
    progress.start(manifest.bytes());
    for file in &manifest.files {
        extract_one(&mut zip, file, folder, progress)?;
    }
    let database = folder.join(DATABASE_ENTRY);
    let summary = ArchiveSummary { database: verify_database_file(&database)?, media_files: manifest.media_files(), bytes: manifest.bytes() };
    Ok(StagedArchive { folder: folder.to_path_buf(), database, created_at: manifest.created_at, summary })
}

/// Extracts one recorded file and checks its size and SHA-256.
fn extract_one<R: Read + Seek>(zip: &mut ZipArchive<R>, file: &ManifestFile, folder: &Path, progress: &Progress) -> Result<()> {
    let target = target_of(folder, &file.path).ok_or_else(|| mismatch(&file.path))?;
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(io_err)?;
    }
    let entry = zip.by_name(&file.path).map_err(|_| mismatch(&file.path))?;
    let mut out = BufWriter::new(File::create(&target).map_err(io_err)?);
    let (bytes, sha256) = copy_hashing(entry, &mut out, progress).map_err(io_err)?;
    out.flush().map_err(io_err)?;
    if bytes != file.bytes || sha256 != file.sha256 {
        return Err(mismatch(&file.path));
    }
    Ok(())
}
