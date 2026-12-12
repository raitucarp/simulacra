//! The files an archive carries beside the database, and which archive paths are safe to
//! extract.

use super::MEDIA_FOLDERS;
use std::path::{Component, Path, PathBuf};

/// One media file: its archive path (`media/a/b.png`), where it is and its size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct MediaFile {
    pub entry: String,
    pub path: PathBuf,
    pub bytes: u64,
}

/// Every file under the media folders of `vault_dir`, sorted by archive path.
pub(super) fn media_files(vault_dir: &Path) -> Vec<MediaFile> {
    let mut files = Vec::new();
    for folder in MEDIA_FOLDERS {
        walk(&vault_dir.join(folder), folder, &mut files);
    }
    files.sort_by(|a, b| a.entry.cmp(&b.entry));
    files
}

fn walk(dir: &Path, prefix: &str, files: &mut Vec<MediaFile>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let (Ok(kind), Ok(meta)) = (entry.file_type(), entry.metadata()) else { continue };
        let entry_name = format!("{prefix}/{}", entry.file_name().to_string_lossy());
        if kind.is_dir() {
            walk(&entry.path(), &entry_name, files);
        } else if kind.is_file() {
            files.push(MediaFile { entry: entry_name, path: entry.path(), bytes: meta.len() });
        }
    }
}

/// Where archive path `entry` goes under `root`, when it is the database or lies inside one
/// of the media folders (no `..`, no absolute paths, no other folders).
pub(super) fn target_of(root: &Path, entry: &str) -> Option<PathBuf> {
    if entry == super::DATABASE_ENTRY {
        return Some(root.join(entry));
    }
    let relative = Path::new(entry);
    let plain = relative.components().all(|part| matches!(part, Component::Normal(_)));
    let first = relative.components().next().and_then(|part| part.as_os_str().to_str());
    let inside = first.is_some_and(|first| MEDIA_FOLDERS.contains(&first)) && relative.components().count() > 1;
    (plain && inside).then(|| root.join(relative))
}
