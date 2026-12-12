//! "Back up now" (U-12): an archive of the vault, its media (images, files, avatar photos and
//! icons) and a manifest, written into `backups/` beside the vault in the background while a
//! pill shows how far it is. The database is copied through its own read-only connection, so
//! saving goes on meanwhile; the finished archive is read back and checked like a restore
//! would. The toast says what it holds and can show it in the folder.

use super::super::jobs::JobKind;
use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::error::Result;
use crate::storage::archive::{stage_archive, write_archive, ArchiveSummary, Progress, BACKUP_EXTENSION};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;
use std::path::{Path, PathBuf};

/// Folder of the vault backups, next to the database.
const BACKUP_DIR: &str = "backups";
/// `simulacra-20261117-210455`
const BACKUP_NAME_FORMAT: &str = "simulacra-%Y%m%d-%H%M%S";
/// Where a written backup is unpacked to be checked (removed right after).
const CHECK_SUFFIX: &str = ".check";

/// Writes the archive, then unpacks it beside itself and checks every file.
fn back_up(db_path: &Path, vault_dir: &Path, out: &Path, progress: &Progress) -> Result<ArchiveSummary> {
    std::fs::create_dir_all(vault_dir.join(BACKUP_DIR)).map_err(|err| crate::error::AppError::DatabaseError(err.to_string()))?;
    let written = write_archive(db_path, vault_dir, out, jiff::Timestamp::now().as_second(), progress)?;
    let check = out.with_extension(format!("{BACKUP_EXTENSION}{CHECK_SUFFIX}"));
    let file = std::fs::File::open(out).map_err(|err| crate::error::AppError::DatabaseError(err.to_string()))?;
    let checked = stage_archive(std::io::BufReader::new(file), &check, &Progress::default());
    let _ = std::fs::remove_dir_all(&check);
    checked.map(|_| written)
}

impl AppView {
    /// Starts a backup (one at a time).
    pub(super) fn backup_vault(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.data.jobs.is_running(JobKind::Backup) {
            return;
        }
        let (Some(vault), Some(dir)) = (self.state.db.clone(), self.state.vault_dir()) else {
            return crate::ui::feedback::failure(t!("prefs.ui.no_vault").to_string(), window, cx);
        };
        let _ = vault.flush(); // every queued save is in the copy
        let db_path = PathBuf::from(vault.path());
        let name = format!("{}.{BACKUP_EXTENSION}", crate::time::local_now().strftime(BACKUP_NAME_FORMAT));
        let out = dir.join(BACKUP_DIR).join(name);
        let target = out.clone();
        let work = move |progress: &Progress| back_up(&db_path, &dir, &target, progress);
        let done = Box::new(move |this: &mut Self, result: Result<ArchiveSummary>, window: &mut Window, cx: &mut Context<Self>| this.backup_done(&out, result, window, cx));
        self.run_job((JobKind::Backup, t!("jobs.backup").to_string()), work, done, window, cx);
    }

    fn backup_done(&mut self, path: &Path, result: Result<ArchiveSummary>, window: &mut Window, cx: &mut Context<Self>) {
        let summary = match result {
            Ok(summary) => summary,
            Err(err) => return crate::ui::feedback::failure(t!("prefs.ui.backup_failed", reason = err.to_string()).to_string(), window, cx),
        };
        let file = path.file_name().map_or_else(|| path.display().to_string(), |name| name.to_string_lossy().into_owned());
        let message = t!("prefs.ui.backup_checked", path = file, posts = summary.database.posts, files = summary.media_files).to_string();
        let folder = path.parent().map(Path::to_path_buf);
        self.toast(ToastKind::Confirmation, Notification::success(message).action(move |_, _, _| show_in_folder(folder.clone())), window, cx);
    }
}

/// The toast's "Show in folder" button.
fn show_in_folder(folder: Option<PathBuf>) -> Button {
    Button::new(crate::ui::dev_ids::TOAST_SHOW_FOLDER).small().ghost().label(t!("prefs.ui.show_in_folder").to_string()).on_click(move |_, window, cx| {
        let opened = folder.as_deref().ok_or_else(|| t!("prefs.ui.no_vault").to_string()).and_then(crate::media::files::open_folder);
        if let Err(reason) = opened {
            crate::ui::feedback::failure(t!("prefs.ui.open_failed", reason = reason).to_string(), window, cx);
        }
    })
}
