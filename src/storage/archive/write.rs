//! Writing an archive: the database copied through its own read-only connection (`VACUUM
//! INTO`, a consistent copy even while the vault worker writes), checked, then zipped with the
//! media folders and the manifest. Everything goes to a `.partial` name first, renamed once
//! complete, so a failed backup never leaves half an archive under the real name.

use super::files::{media_files, MediaFile};
use super::manifest::{copy_hashing, ArchiveSummary, Manifest, ManifestFile, FORMAT};
use super::progress::Progress;
use super::{io_err, DATABASE_ENTRY, MANIFEST_ENTRY};
use crate::error::Result;
use crate::storage::db::verify_database_file;
use rusqlite::{Connection, OpenFlags};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

type Zip = ZipWriter<BufWriter<File>>;

/// A file removed when dropped (the plain database copy, a partial archive).
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// Writes an archive of the database at `db_path` and the media folders of `vault_dir` to
/// `out`, counting bytes on `progress`; what it holds.
pub fn write_archive(db_path: &Path, vault_dir: &Path, out: &Path, created_at: i64, progress: &Progress) -> Result<ArchiveSummary> {
    let partial = Scratch(with_suffix(out, ".partial"));
    let copy = Scratch(with_suffix(out, ".db.partial"));
    copy_database(db_path, &copy.0)?;
    let database = verify_database_file(&copy.0)?;
    let media = media_files(vault_dir);
    let database_bytes = std::fs::metadata(&copy.0).map_err(io_err)?.len();
    progress.start(database_bytes + media.iter().map(|file| file.bytes).sum::<u64>());
    let mut zip = ZipWriter::new(BufWriter::new(File::create(&partial.0).map_err(io_err)?));
    let mut files = vec![add(&mut zip, DATABASE_ENTRY, &copy.0, CompressionMethod::Deflated, progress).map_err(io_err)?];
    for file in &media {
        files.extend(add_media(&mut zip, file, progress)?);
    }
    let manifest = Manifest { format: FORMAT, created_at, files };
    zip.start_file(MANIFEST_ENTRY, options(CompressionMethod::Deflated)).map_err(io_err)?;
    zip.write_all(&serde_json::to_vec_pretty(&manifest).map_err(io_err)?).map_err(io_err)?;
    zip.finish().map_err(io_err)?.flush().map_err(io_err)?;
    std::fs::rename(&partial.0, out).map_err(io_err)?;
    Ok(ArchiveSummary { database, media_files: manifest.media_files(), bytes: manifest.bytes() })
}

/// A consistent copy of the live database, taken without the vault worker.
fn copy_database(db_path: &Path, copy: &Path) -> Result<()> {
    let _ = std::fs::remove_file(copy);
    let conn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX).map_err(io_err)?;
    conn.execute("VACUUM INTO ?1", [copy.to_string_lossy()]).map(|_| ()).map_err(io_err)
}

fn options(method: CompressionMethod) -> SimpleFileOptions {
    SimpleFileOptions::default().compression_method(method).large_file(true)
}

/// Adds the file at `path` as `entry`.
fn add(zip: &mut Zip, entry: &str, path: &Path, method: CompressionMethod, progress: &Progress) -> std::io::Result<ManifestFile> {
    let source = File::open(path)?;
    zip.start_file(entry, options(method)).map_err(std::io::Error::other)?;
    let (bytes, sha256) = copy_hashing(source, &mut *zip, progress)?;
    Ok(ManifestFile { path: entry.to_string(), bytes, sha256 })
}

/// Adds a media file stored as is (images and sounds are compressed already); one that was
/// deleted since the folders were listed is left out.
fn add_media(zip: &mut Zip, file: &MediaFile, progress: &Progress) -> Result<Option<ManifestFile>> {
    match add(zip, &file.entry, &file.path, CompressionMethod::Stored, progress) {
        Ok(added) => Ok(Some(added)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(io_err(err)),
    }
}
