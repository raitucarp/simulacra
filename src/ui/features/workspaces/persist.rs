//! Loading and saving [`WorkspacePrefs`] (`SettingKey::Workspaces` in the settings table).

use super::prefs::WorkspacePrefs;
use crate::storage::{SettingKey, Vault};

/// The stored prefs (defaults without a vault or when unreadable).
pub fn load_workspaces(vault: Option<&Vault>) -> WorkspacePrefs {
    vault
        .and_then(|vault| vault.get_setting(SettingKey::Workspaces).ok().flatten())
        .map(|raw| WorkspacePrefs::from_json(&raw))
        .unwrap_or_default()
}

/// Queues `prefs` for the vault.
pub fn save_workspaces(vault: Option<&Vault>, prefs: &WorkspacePrefs) {
    let Some(vault) = vault else { return };
    if let Err(err) = vault.set_setting(SettingKey::Workspaces, &prefs.to_json()) {
        eprintln!("simulacra: workspaces not saved: {err}");
    }
}
