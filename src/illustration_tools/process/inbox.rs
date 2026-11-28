//! The pack's inbox: `<key>.<ext>` singles in folders and `<sheet-id>.<ext>` sheets at the top,
//! where `<ext>` is jpg, jpeg, png or webp; folders and files starting with `_` or `.` are the
//! tools' own (`_raw/`, `_variants/`) and ignored.

use crate::illustration_tools::paths::join_key;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Image extensions the inbox accepts.
pub const INBOX_EXTS: [&str; 4] = ["jpg", "jpeg", "png", "webp"];

/// The inbox image of a key or sheet id, whatever its extension (the newest if several).
pub fn find_inbox(inbox: &Path, name: &str) -> Option<PathBuf> {
    let candidates = INBOX_EXTS.iter().map(|ext| ext.to_string()).chain(INBOX_EXTS.iter().map(|ext| ext.to_uppercase()));
    let mut best: Option<(SystemTime, PathBuf)> = None;
    for ext in candidates {
        let path = join_key(inbox, &format!("{name}.{ext}"));
        let Ok(modified) = path.metadata().and_then(|m| if m.is_file() { m.modified() } else { Err(std::io::ErrorKind::NotFound.into()) }) else { continue };
        if best.as_ref().is_none_or(|(newest, _)| modified > *newest) {
            best = Some((modified, path));
        }
    }
    best.map(|(_, path)| path)
}

/// Every file under `dir` as its relative components.
fn files(dir: &Path, prefix: &[String], out: &mut Vec<Vec<String>>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let mut parts = prefix.to_vec();
        parts.push(entry.file_name().to_string_lossy().into_owned());
        if entry.path().is_dir() {
            files(&entry.path(), &parts, out);
        } else {
            out.push(parts);
        }
    }
}

/// Every single key and sheet id waiting in `inbox`, in path order.
pub fn inbox_items(inbox: &Path) -> (Vec<String>, Vec<String>) {
    let mut found = Vec::new();
    files(inbox, &[], &mut found);
    found.sort_by_key(|parts| parts.iter().map(|p| p.to_lowercase()).collect::<Vec<_>>());
    let (mut keys, mut sheets) = (Vec::new(), Vec::new());
    for parts in found {
        let Some((stem, ext)) = parts.last().and_then(|name| name.rsplit_once('.')) else { continue };
        if !INBOX_EXTS.contains(&ext.to_lowercase().as_str()) || stem.is_empty() || parts.iter().any(|p| p.starts_with(['_', '.'])) {
            continue;
        }
        let mut name_parts = parts[..parts.len() - 1].to_vec();
        name_parts.push(stem.to_string());
        let name = name_parts.join("/");
        let bucket = if name.contains('/') { &mut keys } else { &mut sheets };
        if !bucket.contains(&name) {
            bucket.push(name);
        }
    }
    (keys, sheets)
}
