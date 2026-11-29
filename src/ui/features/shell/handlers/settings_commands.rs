//! The settings window's command buttons, routed by [`SettingsCommand`] id.

use super::super::view::AppView;
use crate::domain::preferences::{Preferences, ToastKind};
use crate::ui::features::data::DataEvent;
use crate::ui::features::settings::SettingsCommand;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::WindowExt;
use gpui_kit::*;
use rust_i18n::t;
use std::path::{Path, PathBuf};

/// Folder of the vault backups, next to the database.
const BACKUP_DIR: &str = "backups";
/// `simulacra-20261117-210455.db`
const BACKUP_FILE_FORMAT: &str = "simulacra-%Y%m%d-%H%M%S.db";

impl AppView {
    /// Runs one settings command.
    pub(crate) fn run_settings_command(&mut self, command: SettingsCommand, window: &mut Window, cx: &mut Context<Self>) {
        match command {
            SettingsCommand::ReplayWelcome => self.replay_welcome(window, cx),
            SettingsCommand::ShowGuides => self.show_guides_again(window, cx),
            SettingsCommand::OpenDatabaseFolder => self.open_folder(self.state.vault_dir(), window, cx),
            SettingsCommand::OpenMediaFolder => self.open_folder(Some(self.state.media_dir()), window, cx),
            SettingsCommand::Backup => self.backup_vault(window, cx),
            SettingsCommand::ClearCaches => self.clear_caches(window, cx),
            SettingsCommand::ResetAll => self.reset_all_settings(window, cx),
            SettingsCommand::OpenKeymap => {
                self.chrome.is_settings_open = false;
                self.toggle_shortcut_sheet(window, cx);
            }
            SettingsCommand::ReindexEmbeddings => self.rebuild_semantic_index(window, cx),
            SettingsCommand::CancelReindex => self.cancel_semantic_index(window, cx),
            SettingsCommand::Export => self.on_data_event(DataEvent::OpenExport, window, cx),
            SettingsCommand::EncryptedSnapshot => self.on_data_event(DataEvent::OpenSnapshot, window, cx),
            SettingsCommand::RestoreSnapshot => self.on_data_event(DataEvent::OpenRestore, window, cx),
            SettingsCommand::ResetJourney => self.reset_journey_asking(window, cx), // WS4
            SettingsCommand::CopyDevApiToken | SettingsCommand::RegenerateDevApiToken | SettingsCommand::OpenDevApiExplorer => self.run_dev_api_command(command, window, cx), // WS1
        }
        cx.notify();
    }

    /// Opens `folder` (created when missing) in the system file manager (`crate::media::files`).
    fn open_folder(&self, folder: Option<PathBuf>, window: &mut Window, cx: &mut App) {
        let opened = folder.ok_or_else(|| t!("prefs.ui.no_vault").to_string()).and_then(|folder| crate::media::files::open_folder(&folder));
        if let Err(reason) = opened {
            window.push_notification(Notification::error(t!("prefs.ui.open_failed", reason = reason).to_string()), cx);
        }
    }

    /// Writes a consistent copy of the vault into `backups/` beside it.
    fn backup_vault(&self, window: &mut Window, cx: &mut App) {
        let (Some(db), Some(dir)) = (self.state.db.as_ref(), self.state.vault_dir()) else {
            window.push_notification(Notification::error(t!("prefs.ui.no_vault").to_string()), cx);
            return;
        };
        let path = dir.join(BACKUP_DIR).join(crate::time::local_now().strftime(BACKUP_FILE_FORMAT).to_string());
        let target = path.clone();
        let written = std::fs::create_dir_all(dir.join(BACKUP_DIR))
            .map_err(|err| err.to_string())
            .and_then(|()| db.read(move |db| db.backup_to(&target)).map_err(|err| err.to_string()));
        match written {
            Ok(()) => self.toast(ToastKind::Confirmation, Notification::success(saved_to(&path)), window, cx),
            Err(reason) => window.push_notification(Notification::error(t!("prefs.ui.backup_failed", reason = reason).to_string()), cx),
        }
    }

    /// Forgets every cached illustration and avatar raster (they are redrawn on demand) and
    /// the link preview cache (sb C3).
    fn clear_caches(&mut self, window: &mut Window, cx: &mut App) {
        self.clear_media_cache();
        let stale = crate::ui::illustration::forget_illustrations("");
        let count = stale.len();
        stale.into_iter().for_each(|image| image.remove_asset(cx));
        let note = Notification::success(t!("prefs.ui.caches_cleared", count = count).to_string());
        self.toast(ToastKind::Confirmation, note, window, cx);
    }

    /// First click asks for confirmation; the second restores every preference.
    fn reset_all_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.settings_ui.confirming.replace(SettingsCommand::ResetAll) != Some(SettingsCommand::ResetAll) {
            return;
        }
        self.apply_preferences(Preferences::default(), window, cx);
        self.settings_ui.sync_inputs(self.state.preferences(), window, cx);
        let note = Notification::success(t!("prefs.ui.reset_done").to_string());
        self.toast(ToastKind::Confirmation, note, window, cx);
    }
}

/// "Backup saved in the backups folder: <file>": the file name alone, so the toast breaks at a
/// space rather than inside a path (Privacy & Data shows where the vault lives).
fn saved_to(path: &Path) -> String {
    let file = path.file_name().map_or_else(|| path.display().to_string(), |name| name.to_string_lossy().into_owned());
    t!("prefs.ui.backup_saved", path = file).to_string()
}
