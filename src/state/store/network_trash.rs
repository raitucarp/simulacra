//! A trashed network (or the example content) in the store: put back whole, its networks
//! renamed when their name was taken meanwhile; deleted for good with every trace.

use super::network_moves::no_vault;
use super::AppState;
use crate::domain::trash::{TrashBundle, TrashItem, TrashPayload};
use crate::error::Result;

impl AppState {
    /// Writes `bundle` back, takes item `id` out of the Trash and reads the vault again.
    pub(super) fn put_bundle_back(&mut self, id: &str, bundle: &TrashBundle) -> Result<()> {
        let bundle = bundle.clone().with_free_names(&self.networks);
        self.db.clone().ok_or_else(no_vault)?.restore_bundle(id, bundle)?;
        self.reload_from_vault()
    }

    /// Whether some of `bundle` is still in use (a delete that did not finish).
    pub(super) fn bundle_is_live(&self, bundle: &TrashBundle) -> bool {
        let network = bundle.networks.iter().any(|gone| self.networks.iter().any(|network| network.id == gone.id));
        let post = bundle.posts.first().is_some_and(|post| self.get_post(&post.id).is_some());
        let document = bundle.documents.first().is_some_and(|gone| self.documents.iter().any(|doc| doc.id == gone.id));
        network || post || document
    }

    /// After `item` is deleted for good: the kept original files of its documents, and (for a
    /// network) the network's own Trash, deleted with it.
    pub(super) fn forget_what_was_kept(&mut self, item: &TrashItem) {
        match &item.payload {
            TrashPayload::Document { document } => self.forget_import_original(&document.record.provenance.original),
            TrashPayload::Network { bundle } | TrashPayload::Examples { bundle } => {
                bundle.documents.iter().for_each(|doc| self.forget_import_original(&doc.record.provenance.original));
                self.trash.retain(|kept| kept.is_bundle() || !bundle.holds_network(&kept.network_id));
            }
            TrashPayload::Post { .. } => {}
        }
    }
}
