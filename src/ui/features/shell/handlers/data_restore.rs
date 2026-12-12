//! "Restore snapshot…" in the shell (sb F2, U-12): pick a snapshot (with its passphrase) or a
//! backup, verify it in the background (unpacked beside the vault, every file checked against
//! its record and the database's integrity), and only after the user confirms, keep the
//! current vault and media folders as `.pre-restore` copies, swap the restored ones in, and
//! restart so every view reloads from the restored store.

use super::super::jobs::JobKind;
use super::super::view::AppView;
use crate::domain::data::snapshot::SNAPSHOT_EXTENSION;
use crate::storage::archive::{swap_in_media, Progress, BACKUP_EXTENSION};
use crate::storage::data::{open_backup, open_snapshot, pre_restore_path, staged_restore_path, StageFailure, StagedRestore};
use crate::ui::features::data::{format_time, tr, DataEvent, RestoreDialog, RestoreStep};
use gpui_kit::*;
use rust_i18n::t;
use std::path::PathBuf;
use zeroize::Zeroizing;

impl AppView {
    pub(in crate::ui::features::shell) fn on_restore_event(&mut self, event: DataEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            DataEvent::OpenRestore => {
                self.chrome.is_settings_open = false;
                self.clear_passphrases(window, cx);
                self.data.restore = Some(RestoreDialog::new(self.data.inputs.restore_passphrase.clone()));
            }
            DataEvent::PickSnapshotFile => self.pick_snapshot_file(window, cx),
            DataEvent::VerifySnapshot => self.verify_snapshot(window, cx),
            DataEvent::ConfirmRestore => self.confirm_restore(cx),
            _ => self.cancel_restore(window, cx),
        }
    }

    fn with_restore(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut RestoreDialog)) {
        if let Some(dialog) = self.data.restore.as_mut() {
            change(dialog);
        }
        cx.notify();
    }


    fn pick_snapshot_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (snapshots, backups) = (tr("data.snapshot.file_filter"), tr("data.restore.backup_filter"));
        cx.spawn_in(window, async move |view, cx| {
            let dialog = rfd::AsyncFileDialog::new().add_filter(snapshots, &[SNAPSHOT_EXTENSION]).add_filter(backups, &[BACKUP_EXTENSION]);
            let Some(file) = dialog.pick_file().await else { return };
            let path = file.path().to_path_buf();
            let _ = view.update(cx, |this, cx| this.with_restore(cx, |dialog| (dialog.file, dialog.problem, dialog.step) = (Some(path), None, RestoreStep::Choose)));
        })
        .detach();
    }

    /// A snapshot or backup dropped on the window while the restore sheet is open is the one
    /// chosen (as if picked with Choose file…). Returns whether it was taken.
    pub(in crate::ui::features::shell) fn drop_snapshot_file(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) -> bool {
        let restorable = |path: &&PathBuf| path.extension().is_some_and(|ext| [SNAPSHOT_EXTENSION, BACKUP_EXTENSION].iter().any(|known| ext.eq_ignore_ascii_case(known)));
        let (Some(_), Some(path)) = (self.data.restore.as_ref(), paths.iter().find(restorable)) else { return false };
        let path = path.clone();
        self.with_restore(cx, |dialog| (dialog.file, dialog.problem, dialog.step) = (Some(path), None, RestoreStep::Choose));
        true
    }

    fn vault_path(&self) -> Option<PathBuf> {
        self.state.db.as_ref().map(|db| PathBuf::from(db.path())).filter(|path| !path.as_os_str().is_empty())
    }

    /// Opens the chosen snapshot (with the typed passphrase) or backup into a staging place
    /// beside the vault and checks every file there, in the background under a pill.
    fn verify_snapshot(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(dialog), Some(db_path)) = (self.data.restore.as_ref(), self.vault_path()) else { return };
        let Some(file) = dialog.file.clone().filter(|_| !dialog.busy) else { return };
        let passphrase = (!dialog.is_backup()).then(|| Zeroizing::new(dialog.passphrase.read(cx).value().to_string()));
        self.clear_passphrases(window, cx);
        self.with_restore(cx, |dialog| (dialog.busy, dialog.problem) = (true, None));
        let staged = staged_restore_path(&db_path);
        let work = move |progress: &Progress| match passphrase {
            Some(passphrase) => open_snapshot(&file, &passphrase, &staged, progress),
            None => open_backup(&file, &staged, progress),
        };
        let done = Box::new(|this: &mut Self, opened, _: &mut Window, cx: &mut Context<Self>| this.snapshot_verified(opened, cx));
        self.run_job((JobKind::Restore, t!("jobs.restore_check").to_string()), work, done, window, cx);
    }

    fn snapshot_verified(&mut self, opened: Result<StagedRestore, StageFailure>, cx: &mut Context<Self>) {
        match opened {
            Ok(staged) => {
                let created_at = jiff::Timestamp::from_second(staged.created_at).ok().map(format_time).unwrap_or_default();
                let (summary, files) = (staged.summary, staged.media_files);
                self.data.staged = Some(staged);
                let step = RestoreStep::Verified { created_at, posts: summary.posts, profiles: summary.profiles, documents: summary.documents, files };
                self.with_restore(cx, |dialog| (dialog.busy, dialog.step) = (false, step));
            }
            Err(failure) => {
                let problem = match failure {
                    StageFailure::Snapshot(error) => tr(&format!("data.snapshot.error.{}", error.key())),
                    StageFailure::File(reason) => t!("data.restore.file_error", reason = reason).to_string(),
                    StageFailure::NotAVault(reason) => t!("data.restore.not_a_vault", reason = reason).to_string(),
                };
                self.with_restore(cx, |dialog| (dialog.busy, dialog.problem) = (false, Some(problem)));
            }
        }
    }

    /// Keeps the current vault beside it, swaps the verified database in, then the media
    /// folders it carried (the replaced ones are kept too), and restarts.
    fn confirm_restore(&mut self, cx: &mut Context<Self>) {
        let (Some(staged), Some(vault), Some(db_path)) = (self.data.staged.clone(), self.state.db.clone(), self.vault_path()) else { return };
        let keep = pre_restore_path(&db_path);
        let media = |()| match (&staged.files, db_path.parent()) {
            (Some(folder), Some(vault_dir)) => swap_in_media(folder, vault_dir).map(|_| ()),
            _ => Ok(()),
        };
        match vault.restore_database(staged.path.clone(), keep).and_then(media) {
            Ok(()) => {
                staged.discard();
                restart_app(cx);
            }
            Err(err) => self.with_restore(cx, |dialog| dialog.problem = Some(t!("data.restore.failed", reason = err.to_string()).to_string())),
        }
    }

    /// Closes the sheet; what was staged and never confirmed is deleted.
    fn cancel_restore(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(staged) = self.data.staged.take() {
            staged.discard();
        }
        self.clear_passphrases(window, cx);
        self.data.restore = None;
    }
}

/// Starts a fresh copy of the app (same environment, so the same vault) and quits this one.
fn restart_app(cx: &mut App) {
    if let Ok(exe) = std::env::current_exe() {
        if let Err(err) = std::process::Command::new(exe).spawn() {
            eprintln!("simulacra: restart after restore failed: {err}");
        }
    }
    cx.quit();
}
