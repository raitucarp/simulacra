//! The archive's manifest: every file it carries with its size and SHA-256, so a restore can
//! check each one, and copying while hashing.

use super::progress::Progress;
use crate::storage::db::DatabaseSummary;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};

/// Version of the manifest layout.
pub(super) const FORMAT: u32 = 1;
const CHUNK: usize = 64 * 1024;

/// What an archive carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Manifest {
    pub format: u32,
    /// When the archive was written (Unix seconds).
    pub created_at: i64,
    pub files: Vec<ManifestFile>,
}

/// One carried file: its path inside the archive (`/`-separated), size and SHA-256 (hex).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct ManifestFile {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
}

/// What a written or staged archive holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ArchiveSummary {
    pub database: DatabaseSummary,
    /// Media files beside the database (images, files, avatar photos, icons).
    pub media_files: usize,
    /// Bytes of every carried file.
    pub bytes: u64,
}

impl Manifest {
    /// Files other than the database.
    pub fn media_files(&self) -> usize {
        self.files.iter().filter(|file| file.path != super::DATABASE_ENTRY).count()
    }

    /// Bytes of every carried file.
    pub fn bytes(&self) -> u64 {
        self.files.iter().map(|file| file.bytes).sum()
    }
}

/// Copies `from` into `to`, counting the bytes on `progress`; the size and SHA-256 copied.
pub(super) fn copy_hashing(mut from: impl Read, mut to: impl Write, progress: &Progress) -> std::io::Result<(u64, String)> {
    let (mut hasher, mut buffer, mut bytes) = (Sha256::new(), vec![0u8; CHUNK], 0u64);
    loop {
        let read = from.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        to.write_all(&buffer[..read])?;
        bytes += read as u64;
        progress.advance(read as u64);
    }
    let hex = hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
    Ok((bytes, hex))
}
