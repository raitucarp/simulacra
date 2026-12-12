//! Deleting and merging networks (Manage networks). A deleted network goes to the Trash as one
//! item with everything it held (or, when its content was moved elsewhere first, empty), so it
//! can be put back for [`crate::domain::trash::KEEP_DAYS`] days. The open network and the only
//! one are never deleted: the app always has a network to show.

use super::network_moves::no_vault;
use super::AppState;
use crate::domain::trash::TrashItem;
use crate::domain::NetworkId;
use crate::error::{AppError, Result};
use crate::state::seed::seed_profiles;
use crate::storage::BundleSpec;
use jiff::Timestamp;

/// Why a network cannot be deleted or merged away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkRefusal {
    /// It is the network that is open.
    Open,
    /// It is the only network.
    Only,
}

impl AppState {
    /// Why network `id` must stay, if it must.
    pub fn network_refusal(&self, id: &NetworkId) -> Option<NetworkRefusal> {
        if self.networks.len() <= 1 {
            Some(NetworkRefusal::Only)
        } else if &self.active_network_id == id {
            Some(NetworkRefusal::Open)
        } else {
            None
        }
    }

    fn check_deletable(&self, id: &NetworkId) -> Result<()> {
        if !self.networks.iter().any(|network| &network.id == id) {
            return Err(AppError::NetworkNotFound(id.to_string()));
        }
        match self.network_refusal(id) {
            Some(_) => Err(AppError::NetworkKept(id.to_string())),
            None => Ok(()),
        }
    }

    /// Puts network `id` and everything it holds in the Trash at `now`; the item.
    pub fn delete_network(&mut self, id: &NetworkId, now: Timestamp) -> Result<TrashItem> {
        self.check_deletable(id)?;
        let vault = self.db.clone().ok_or_else(no_vault)?;
        let seeds = seed_profiles().into_iter().map(|profile| profile.id).collect();
        let spec = BundleSpec { networks: vec![id.clone()], posts: Vec::new(), documents: Vec::new(), profiles: Vec::new(), examples_from: None, seeds, at: now };
        let item = vault.trash_bundle(spec)?;
        self.reload_from_vault()?;
        Ok(item)
    }

    /// Moves everything network `from` holds into network `into`, then puts the empty `from` in
    /// the Trash at `now` (a merge, or a delete that keeps the content); the item.
    pub fn merge_network(&mut self, from: &NetworkId, into: &NetworkId, now: Timestamp) -> Result<TrashItem> {
        self.check_deletable(from)?;
        if from == into || !self.networks.iter().any(|network| &network.id == into) {
            return Err(AppError::NetworkNotFound(into.to_string()));
        }
        let item = self.db.clone().ok_or_else(no_vault)?.merge_network(from, into, now)?;
        self.reload_from_vault()?;
        Ok(item)
    }
}
