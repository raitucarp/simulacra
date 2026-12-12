//! Rolling the store back to what the vault holds (U-11). Writes are queued and applied off the
//! UI thread, so the store changes first; when a write then fails, every persisted collection
//! and setting is read again (after every write queued so far), and the store shows only what
//! was stored, as a restart would. What lives only for the session is kept: the open screen,
//! the typed draft, the day filter, the link previews and the chosen network and persona.

use super::snapshot::VaultSnapshot;
use super::AppState;
use crate::error::{AppError, Result};

impl AppState {
    /// Reloads the store from the vault, keeping the session-only fields. Nothing changes
    /// without a vault, or when the vault reads as empty (it is never seeded again here).
    pub fn reload_from_vault(&mut self) -> Result<()> {
        let Some(vault) = self.db.clone() else { return Ok(()) };
        let snapshot = vault.read(VaultSnapshot::read)?.ok_or_else(|| AppError::DatabaseError("empty vault".into()))?;
        let mut fresh = Self::from_snapshot(snapshot, &vault);
        self.keep_session_in(&mut fresh);
        *self = fresh;
        Ok(())
    }

    /// Moves what only lives for the session into `fresh`.
    fn keep_session_in(&mut self, fresh: &mut Self) {
        fresh.active_tab = self.active_tab;
        fresh.draft_text = std::mem::take(&mut self.draft_text);
        fresh.feed_day_filter = self.feed_day_filter.take();
        fresh.media = std::mem::take(&mut self.media);
        fresh.engagement = self.engagement + 1;
        if fresh.networks.iter().any(|network| network.id == self.active_network_id) {
            fresh.active_network_id = self.active_network_id.clone();
        }
        if fresh.user_profiles.iter().any(|profile| profile.id == self.active_profile_id) {
            fresh.active_profile_id = self.active_profile_id.clone();
        }
        // The old index rebuilt over the fresh posts: its revision keeps counting up, so every
        // view keyed on it refreshes.
        fresh.index = std::mem::take(&mut self.index);
        fresh.rebuild_indices();
    }
}
