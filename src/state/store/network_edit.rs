//! Renaming a network and editing its description (Manage networks): the name is checked as
//! when a network is created (not empty, not too long, not another network's), the slug
//! follows it, and the description is trimmed.

use super::network_create::{network_slug, validate_network_name, NetworkNameError};
use super::AppState;
use crate::domain::NetworkId;
use crate::storage::SettingKey;

/// Longest accepted network description, in characters.
pub const MAX_NETWORK_DESCRIPTION_CHARS: usize = 280;

impl AppState {
    /// Gives network `id` the name `raw_name` and the description `raw_description`.
    pub fn edit_network(&mut self, id: &NetworkId, raw_name: &str, raw_description: &str) -> Result<(), NetworkNameError> {
        let others: Vec<_> = self.networks.iter().filter(|network| &network.id != id).cloned().collect();
        let name = validate_network_name(raw_name, &others)?;
        let description: String = raw_description.trim().chars().take(MAX_NETWORK_DESCRIPTION_CHARS).collect();
        let Some(position) = self.networks.iter().position(|network| &network.id == id) else {
            return Err(NetworkNameError::Storage(crate::error::AppError::NetworkNotFound(id.to_string()).to_string()));
        };
        let mut edited = self.networks[position].clone();
        (edited.slug, edited.name, edited.description) = (network_slug(&name), name, description);
        if let Some(ref db) = self.db {
            db.save_network(&edited).map_err(|err| NetworkNameError::Storage(err.to_string()))?;
        }
        self.networks[position] = edited;
        Ok(())
    }
}

/// When each network was last opened, by id (JSON in the settings table).
type LastUsed = std::collections::BTreeMap<String, jiff::Timestamp>;

impl AppState {
    /// Remembers that network `id` was opened at `at`.
    pub(super) fn note_network_use(&self, id: &NetworkId, at: jiff::Timestamp) {
        let Some(ref db) = self.db else { return };
        let id = id.to_string();
        let _ = db.write(move |db| {
            let mut used: LastUsed = db.get_setting(SettingKey::NetworksLastUsed)?.and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default();
            used.insert(id, at);
            db.set_setting(SettingKey::NetworksLastUsed, &serde_json::to_string(&used).unwrap_or_default())
        });
    }

    /// When each network was last opened (empty without a vault).
    pub fn networks_last_used(&self) -> std::collections::HashMap<NetworkId, jiff::Timestamp> {
        let Some(ref db) = self.db else { return Default::default() };
        let stored = db.read(|db| db.get_setting(SettingKey::NetworksLastUsed)).ok().flatten();
        let used: LastUsed = stored.and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default();
        used.into_iter().map(|(id, at)| (NetworkId::new(id), at)).collect()
    }
}
