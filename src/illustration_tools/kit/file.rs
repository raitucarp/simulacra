//! Filing downloaded images into the inbox: the JPEG/PNG/WebP files downloaded since the last
//! filing, in download order, go to the open jobs in page order, each checked against its job's
//! Flow aspect. The first misfit stops the filing. Files are moved, never deleted.

use super::jobs::{aspect_fits, is_done, KitJob};
use super::ledger::{millis, Ledger};
use crate::illustration_tools::paths::join_key;
use std::path::{Path, PathBuf};

/// Image types a download may have.
const DOWNLOAD_EXTS: [&str; 4] = ["jpg", "jpeg", "png", "webp"];

/// A downloaded file and when it was last modified (ms).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Download {
    pub path: PathBuf,
    pub modified: u64,
}

/// What a filing did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filing {
    /// `(download, job, inbox file)` for each filed download.
    pub filed: Vec<(PathBuf, String, PathBuf)>,
    /// Why filing stopped, when a download did not fit its job.
    pub misfit: Option<String>,
    /// Downloads left where they are.
    pub left: Vec<PathBuf>,
}

/// The image files in `from` modified at or after `since` (ms), oldest first.
pub fn downloads_since(from: &Path, since: u64) -> Vec<Download> {
    let Ok(entries) = std::fs::read_dir(from) else { return Vec::new() };
    let is_image = |path: &Path| path.extension().is_some_and(|ext| DOWNLOAD_EXTS.contains(&ext.to_string_lossy().to_lowercase().as_str()));
    let mut found: Vec<Download> = entries
        .flatten()
        .filter(|e| e.path().is_file() && is_image(&e.path()))
        .filter_map(|e| Some(Download { modified: millis(e.metadata().ok()?.modified().ok()?), path: e.path() }))
        .filter(|d| d.modified >= since)
        .collect();
    found.sort_by(|a, b| (a.modified, &a.path).cmp(&(b.modified, &b.path)));
    found
}

/// Moves `from` to `to`, across folders or drives (the source goes only once copied).
fn move_file(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to.parent().unwrap_or(Path::new(".")))?;
    std::fs::rename(from, to).or_else(|_| std::fs::copy(from, to).and_then(|_| std::fs::remove_file(from)))
}

/// Files `download` as `job` into `pack_inbox`: the inbox file, or why it does not fit.
fn file_one(download: &Download, job: &KitJob, pack_inbox: &Path, ledger: &mut Ledger) -> Result<Result<PathBuf, String>, String> {
    let name = download.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let Ok((width, height)) = image::image_dimensions(&download.path) else { return Ok(Err(format!("{name} is not a readable image"))) };
    if !aspect_fits(width, height, &job.aspect) {
        let ratio = f64::from(width) / f64::from(height.max(1));
        return Ok(Err(format!("{name} is {width}x{height} ({ratio:.3}), but {} needs {}", job.id, job.aspect)));
    }
    let ext = download.path.extension().map_or_else(|| "jpg".to_string(), |e| e.to_string_lossy().to_lowercase());
    let to = join_key(pack_inbox, &format!("{}.{ext}", job.id));
    move_file(&download.path, &to).map_err(|e| format!("{name} -> {}: {e}", to.display()))?;
    ledger.record(&download.path, &job.id, &to, download.modified);
    Ok(Ok(to))
}

/// Files `downloads` (oldest first) as the open jobs of `jobs`, in order, until one misfits.
pub fn file_in_order(jobs: &[KitJob], downloads: &[Download], pack_inbox: &Path, ledger: &mut Ledger) -> Result<Filing, String> {
    let mut filing = Filing::default();
    let mut open = jobs.iter().filter(|job| !job.done && !is_done(pack_inbox, &job.id));
    let mut rest = downloads.iter();
    for download in rest.by_ref() {
        let Some(job) = open.next() else {
            filing.left.push(download.path.clone());
            continue;
        };
        match file_one(download, job, pack_inbox, ledger)? {
            Ok(to) => filing.filed.push((download.path.clone(), job.id.clone(), to)),
            Err(misfit) => {
                filing.misfit = Some(misfit);
                filing.left.push(download.path.clone());
                break;
            }
        }
    }
    filing.left.extend(rest.map(|d| d.path.clone()));
    Ok(filing)
}

/// Files only the newest of `downloads` as job `id`.
pub fn file_as(jobs: &[KitJob], downloads: &[Download], pack_inbox: &Path, ledger: &mut Ledger, id: &str) -> Result<Filing, String> {
    let job = jobs.iter().find(|job| job.id == id).ok_or_else(|| format!("no job '{id}' for this pack"))?;
    if is_done(pack_inbox, id) {
        return Err(format!("{id} is already in the inbox; move its file away first"));
    }
    let newest = downloads.last().ok_or("no new download to file")?;
    let mut filing = Filing { left: downloads[..downloads.len() - 1].iter().map(|d| d.path.clone()).collect(), ..Filing::default() };
    match file_one(newest, job, pack_inbox, ledger)? {
        Ok(to) => filing.filed.push((newest.path.clone(), job.id.clone(), to)),
        Err(misfit) => {
            filing.misfit = Some(misfit);
            filing.left.push(newest.path.clone());
        }
    }
    Ok(filing)
}
