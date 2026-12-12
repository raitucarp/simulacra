//! Vault archives (U-12): one zip holding a consistent copy of the database and every file the
//! vault keeps beside it (generated and attached media, avatar photos, icon sets), with a
//! manifest of each file's size and SHA-256.
//!
//! - [`write_archive`]: "Back up now" writes one into `backups/`; an encrypted snapshot seals
//!   one. The database is copied through its own read-only connection, so the vault worker
//!   (and every save) carries on while a backup runs.
//! - [`stage_archive`]: a restore extracts one into a staging folder and checks every file
//!   against the manifest, and the database's integrity, before anything is replaced.
//! - [`swap_in_media`]: after the database was restored, the staged folders take the place of
//!   the vault's, which are kept beside them.

mod files;
mod manifest;
mod progress;
mod read;
mod swap;
mod write;

#[cfg(test)]
mod tests;

pub use manifest::ArchiveSummary;
pub use progress::Progress;
pub use read::{is_archive, stage_archive, StagedArchive};
pub use swap::swap_in_media;
pub use write::write_archive;

use crate::error::AppError;

/// The database inside an archive.
pub const DATABASE_ENTRY: &str = "simulacra.db";
/// The manifest inside an archive.
const MANIFEST_ENTRY: &str = "manifest.json";
/// Extension of a backup file.
pub const BACKUP_EXTENSION: &str = "zip";
/// Folders beside the database an archive carries (the downloaded packs are fetched again).
pub const MEDIA_FOLDERS: [&str; 3] = [crate::storage::media::MEDIA_DIR_NAME, crate::storage::avatars::AVATARS_DIR, crate::icons::SYMBOLS_DIR_NAME];

/// Maps a file-system or zip error into the application's error.
fn io_err(err: impl ToString) -> AppError {
    AppError::DatabaseError(err.to_string())
}
