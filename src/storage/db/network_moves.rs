//! Moving content between networks (Manage networks): everything a network holds, or chosen
//! posts, documents and agents, each move in one transaction.
//!
//! The tables keyed by a network: `posts`, `documents`, `collections`, `profiles` (agents and
//! personas kept to one network), `review_items`, `review_log`, `learning_goals`,
//! `learning_tutor_sessions`, `learning_palaces` (whose JSON records carry the network too) and
//! `trash` (whose kept posts and documents carry it as well). Everything else is keyed by a
//! post, document, collection or agent id and follows them without a change: reactions,
//! earlier versions, the meaning index, bookmarks, collection items, catalogue rows, beliefs.

use super::{db_err, Database};
use crate::domain::review::Anchor;
use crate::domain::trash::TrashPayload;
use crate::domain::{NetworkId, PostId, ProfileId};
use crate::error::Result;
use rusqlite::params;

/// Every row of network `?1` moves to network `?2`.
const MOVE_ALL: &[&str] = &[
    "UPDATE posts SET network_id = ?2 WHERE network_id = ?1",
    "UPDATE documents SET network_id = ?2 WHERE network_id = ?1",
    "UPDATE collections SET network_id = ?2 WHERE network_id = ?1",
    "UPDATE profiles SET network_id = ?2 WHERE network_id = ?1",
    "UPDATE review_items SET network_id = ?2 WHERE network_id = ?1",
    "UPDATE review_log SET network_id = ?2, entry_json = json_set(entry_json, '$.network_id', ?2) WHERE network_id = ?1 AND json_valid(entry_json)",
    "UPDATE learning_goals SET network_id = ?2, record_json = json_set(record_json, '$.network_id', ?2) WHERE network_id = ?1 AND json_valid(record_json)",
    "UPDATE learning_tutor_sessions SET network_id = ?2, record_json = json_set(record_json, '$.network_id', ?2) WHERE network_id = ?1 AND json_valid(record_json)",
    "UPDATE learning_palaces SET network_id = ?2, record_json = json_set(record_json, '$.network_id', ?2) WHERE network_id = ?1 AND json_valid(record_json)",
];
const MOVE_POST: &str = "UPDATE posts SET network_id = ?2 WHERE id = ?1";
const MOVE_DOCUMENT: &str = "UPDATE documents SET network_id = ?2 WHERE id = ?1";
const MOVE_PROFILE: &str = "UPDATE profiles SET network_id = ?2 WHERE id = ?1";
/// The review cards of the source `?1` (`post:<id>` / `document:<id>`), with their answers.
const MOVE_CARDS: &str = "UPDATE review_items SET network_id = ?2 WHERE anchor_key = ?1";
const MOVE_ANSWERS: &str = "UPDATE review_log SET network_id = ?2, entry_json = json_set(entry_json, '$.network_id', ?2) WHERE card_id IN (SELECT id FROM review_items WHERE anchor_key = ?1) AND json_valid(entry_json)";

/// Chosen content of one network, bound for another.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MoveSpec {
    /// Every post to move (threads already gathered whole by the store).
    pub posts: Vec<PostId>,
    pub documents: Vec<String>,
    pub profiles: Vec<ProfileId>,
}

impl Database {
    /// Moves everything network `from` holds into network `to`, all or nothing.
    pub fn move_network_content(&self, from: &NetworkId, to: &NetworkId) -> Result<()> {
        let transaction = self.conn.unchecked_transaction().map_err(db_err)?;
        self.move_network_rows(from, to)?;
        transaction.commit().map_err(db_err)
    }

    /// The rows of [`Self::move_network_content`], inside the caller's transaction.
    pub(super) fn move_network_rows(&self, from: &NetworkId, to: &NetworkId) -> Result<()> {
        for statement in MOVE_ALL {
            self.conn.execute(statement, params![from.as_str(), to.as_str()]).map_err(db_err)?;
        }
        self.move_trash_rows(from, to)
    }

    /// Re-homes network `from`'s Trash in network `to`, with the network its kept posts and
    /// documents go back to.
    fn move_trash_rows(&self, from: &NetworkId, to: &NetworkId) -> Result<()> {
        for mut item in self.load_trash()?.into_iter().filter(|item| &item.network_id == from && !item.is_bundle()) {
            item.network_id = to.clone();
            match &mut item.payload {
                TrashPayload::Post { posts, .. } => posts.iter_mut().for_each(|post| post.network_id = to.clone()),
                TrashPayload::Document { document } => document.network_id = to.clone(),
                TrashPayload::Network { .. } | TrashPayload::Examples { .. } => {}
            }
            self.save_trash_item(&item)?;
        }
        Ok(())
    }

    /// Moves the chosen posts, documents and profiles (with the review cards made from those
    /// posts and documents) into network `to`, all or nothing.
    pub fn move_to_network(&self, spec: &MoveSpec, to: &NetworkId) -> Result<()> {
        let transaction = self.conn.unchecked_transaction().map_err(db_err)?;
        let to = to.as_str();
        for post in &spec.posts {
            self.conn.execute(MOVE_POST, params![post.as_str(), to]).map_err(db_err)?;
            self.move_cards(&Anchor::post(post).key(), to)?;
        }
        for document in &spec.documents {
            self.conn.execute(MOVE_DOCUMENT, params![document, to]).map_err(db_err)?;
            self.move_cards(&Anchor::passage(document.as_str(), None, "").key(), to)?;
        }
        for profile in &spec.profiles {
            self.conn.execute(MOVE_PROFILE, params![profile.as_str(), to]).map_err(db_err)?;
        }
        transaction.commit().map_err(db_err)
    }

    fn move_cards(&self, anchor: &str, to: &str) -> Result<()> {
        self.conn.execute(MOVE_ANSWERS, params![anchor, to]).map_err(db_err)?;
        self.conn.execute(MOVE_CARDS, params![anchor, to]).map_err(db_err).map(|_| ())
    }
}
