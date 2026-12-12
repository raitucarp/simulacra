//! Vault operations of Manage networks. Moves are queued writes; putting a network in the
//! Trash, merging and putting one back are round trips (after every earlier write), so the
//! store hears at once whether they landed and can read the vault again.

use super::Vault;
use crate::domain::trash::{TrashBundle, TrashItem};
use crate::domain::NetworkId;
use crate::error::Result;
use crate::storage::{BundleSpec, MoveSpec};
use jiff::Timestamp;

impl Vault {
    /// Moves everything network `from` holds into `to`.
    pub fn move_network_content(&self, from: &NetworkId, to: &NetworkId) -> Result<()> {
        let (from, to) = (from.clone(), to.clone());
        self.read(move |db| db.move_network_content(&from, &to))
    }

    /// Moves the chosen content into network `to`.
    pub fn move_to_network(&self, spec: MoveSpec, to: &NetworkId) -> Result<()> {
        let to = to.clone();
        self.read(move |db| db.move_to_network(&spec, &to))
    }

    /// Puts what `spec` names in the Trash as one item; the item.
    pub fn trash_bundle(&self, spec: BundleSpec) -> Result<TrashItem> {
        self.read(move |db| db.trash_bundle(&spec))
    }

    /// Merges network `from` into `into` and puts the empty `from` in the Trash; the item.
    pub fn merge_network(&self, from: &NetworkId, into: &NetworkId, at: Timestamp) -> Result<TrashItem> {
        let (from, into) = (from.clone(), into.clone());
        self.read(move |db| db.merge_network(&from, &into, at))
    }

    /// Writes `bundle` back and takes item `id` out of the Trash.
    pub fn restore_bundle(&self, id: &str, bundle: TrashBundle) -> Result<()> {
        let id = id.to_string();
        self.read(move |db| db.restore_bundle(&id, &bundle))
    }

    /// Queues deleting item `id` and every trace of `bundle` for good.
    pub fn purge_bundle(&self, id: &str, bundle: TrashBundle) -> Result<()> {
        let id = id.to_string();
        self.write(move |db| db.purge_bundle(&id, &bundle))
    }
}
