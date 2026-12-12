//! A network (or the example content) into the Trash and back, each in one transaction: the
//! Trash keeps the item first, then its rows go; putting it back writes them again and takes
//! the item out. See [`crate::domain::trash::TrashBundle`] for what the item holds.

use super::{db_err, Database};
use crate::domain::trash::{TrashBundle, TrashItem};
use crate::domain::{NetworkId, PostId, ProfileId, ProfileRole};
use crate::error::{AppError, Result};
use jiff::Timestamp;
use rusqlite::params;

/// What goes into the Trash: whole networks, plus single posts, documents and profiles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleSpec {
    pub networks: Vec<NetworkId>,
    pub posts: Vec<PostId>,
    pub documents: Vec<String>,
    pub profiles: Vec<ProfileId>,
    /// `Some(open network)`: the item is the example content, else a network item.
    pub examples_from: Option<NetworkId>,
    /// The seed profiles: those among the deleted are remembered, so no startup brings them back.
    pub seeds: Vec<ProfileId>,
    pub at: Timestamp,
}

/// The rows of one deleted post.
const DELETE_POST_ROWS: &[&str] = &["DELETE FROM post_reactions WHERE post_id = ?1", "DELETE FROM posts WHERE id = ?1"];
/// The rows of one deleted document (its catalogue record, memberships and search row).
const DELETE_DOCUMENT_ROWS: &[&str] = &[
    "DELETE FROM document_subjects WHERE document_id = ?1",
    "DELETE FROM collection_documents WHERE document_id = ?1",
    "DELETE FROM documents_fts WHERE document_id = ?1",
    "DELETE FROM catalogue_records WHERE document_id = ?1",
    "DELETE FROM documents WHERE id = ?1",
];
const DELETE_PROFILE: &str = "DELETE FROM profiles WHERE id = ?1";
const DELETE_NETWORK: &str = "DELETE FROM networks WHERE id = ?1";

fn not_a_network() -> AppError {
    AppError::NetworkNotFound(String::new())
}

impl Database {
    /// Moves what `spec` names into the Trash as one item, all or nothing; the item.
    pub fn trash_bundle(&self, spec: &BundleSpec) -> Result<TrashItem> {
        let transaction = self.conn.unchecked_transaction().map_err(db_err)?;
        let item = self.trash_bundle_rows(spec)?;
        transaction.commit().map_err(db_err)?;
        Ok(item)
    }

    /// Moves everything network `from` holds into `into`, then puts the empty network in the
    /// Trash, all or nothing (a merge, or a delete that keeps the content); the item.
    pub fn merge_network(&self, from: &NetworkId, into: &NetworkId, at: Timestamp) -> Result<TrashItem> {
        let transaction = self.conn.unchecked_transaction().map_err(db_err)?;
        self.move_network_rows(from, into)?;
        let spec = BundleSpec { networks: vec![from.clone()], posts: Vec::new(), documents: Vec::new(), profiles: Vec::new(), examples_from: None, seeds: Vec::new(), at };
        let item = self.trash_bundle_rows(&spec)?;
        transaction.commit().map_err(db_err)?;
        Ok(item)
    }

    fn trash_bundle_rows(&self, spec: &BundleSpec) -> Result<TrashItem> {
        let bundle = self.gather_bundle(spec)?;
        let item = match &spec.examples_from {
            Some(from) => TrashItem::examples(bundle.clone(), from.clone(), spec.at),
            None => TrashItem::network(bundle.clone(), spec.at).ok_or_else(not_a_network)?,
        };
        self.save_trash_item(&item)?; // first: the Trash holds it before its rows go
        self.delete_bundle_rows(&bundle, &spec.seeds)?;
        Ok(item)
    }

    /// Everything `spec` names, read from the vault.
    fn gather_bundle(&self, spec: &BundleSpec) -> Result<TrashBundle> {
        let whole = |network: &NetworkId| spec.networks.contains(network);
        let posts: Vec<_> = self.load_posts()?.into_iter().filter(|post| whole(&post.network_id) || spec.posts.contains(&post.id)).collect();
        let reactions = self.load_reactions()?.into_iter().filter(|row| posts.iter().any(|post| post.id == row.post_id)).collect();
        let documents = self.load_all_documents()?.into_iter().filter(|doc| whole(&doc.network_id) || spec.documents.contains(&doc.id)).collect();
        let kept_to = |profile: &crate::domain::Profile| profile.network_id.as_ref().is_some_and(whole) && profile.role != ProfileRole::UserPrimary;
        let profiles = self.load_profiles()?.into_iter().filter(|profile| kept_to(profile) || spec.profiles.contains(&profile.id)).collect();
        let networks = self.load_networks()?.into_iter().filter(|network| whole(&network.id)).collect();
        Ok(TrashBundle { networks, posts, reactions, documents, profiles })
    }

    fn delete_bundle_rows(&self, bundle: &TrashBundle, seeds: &[ProfileId]) -> Result<()> {
        let each = |statements: &[&str], id: &str| statements.iter().try_for_each(|sql| self.conn.execute(sql, params![id]).map(|_| ()).map_err(db_err));
        bundle.posts.iter().try_for_each(|post| each(DELETE_POST_ROWS, post.id.as_str()))?;
        bundle.documents.iter().try_for_each(|doc| each(DELETE_DOCUMENT_ROWS, &doc.id))?;
        for profile in &bundle.profiles {
            each(&[DELETE_PROFILE], profile.id.as_str())?;
            if seeds.contains(&profile.id) {
                self.dismiss_seed(&profile.id)?;
            }
        }
        bundle.networks.iter().try_for_each(|network| each(&[DELETE_NETWORK], network.id.as_str()))
    }

    /// Writes every row of `bundle` back and takes item `id` out of the Trash, all or nothing.
    pub fn restore_bundle(&self, id: &str, bundle: &TrashBundle) -> Result<()> {
        let transaction = self.conn.unchecked_transaction().map_err(db_err)?;
        bundle.networks.iter().try_for_each(|network| self.save_network(network))?;
        bundle.profiles.iter().try_for_each(|profile| self.save_profile(profile))?;
        bundle.posts.iter().try_for_each(|post| self.save_post(post))?;
        bundle.reactions.iter().try_for_each(|row| self.save_reaction(row))?;
        bundle.documents.iter().try_for_each(|doc| self.write_document_rows(doc))?;
        self.delete_trash_item(id)?;
        transaction.commit().map_err(db_err)
    }
}
