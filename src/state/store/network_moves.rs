//! Moving content from one network to another (Manage networks). Threads stay together: a post
//! moves with the whole thread it belongs to (its root and every reply below), with its instant
//! reposts; reactions, earlier versions and review cards follow their post. Quotes, links and
//! [[wikilinks]] name posts by id, so they keep showing and opening a moved post.
//!
//! The vault moves everything in one transaction; the store then reads the vault again, so
//! every list (feed, scheduled queue, rules, publications, canvases) shows the move at once.

use super::AppState;
use crate::domain::{NetworkId, Post, PostId, ProfileId};
use crate::error::{AppError, Result};
use crate::storage::MoveSpec;
use std::collections::BTreeSet;

/// What to move out of a network.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MoveChoice {
    /// Every post (the chosen `posts` are then ignored).
    pub all_posts: bool,
    pub posts: Vec<PostId>,
    pub agents: Vec<ProfileId>,
    pub documents: Vec<String>,
}

/// How much moved.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MoveReport {
    pub posts: usize,
    pub agents: usize,
    pub documents: usize,
}

/// The error of a vault that is not open (nothing can be moved for good).
pub(super) fn no_vault() -> AppError {
    AppError::DatabaseError("the vault is not open".into())
}

impl AppState {
    /// Every post of every list (feed, scheduled, rules, publications).
    pub(super) fn every_post(&self) -> impl Iterator<Item = &Post> {
        self.posts.iter().chain(self.scheduled.iter()).chain(self.rules.posts()).chain(self.publications.posts())
    }

    /// Moves `choice` out of network `from` into network `to`; how much moved.
    pub fn move_network_items(&mut self, from: &NetworkId, to: &NetworkId, choice: &MoveChoice) -> Result<MoveReport> {
        self.check_move(from, to)?;
        let posts: Vec<PostId> = match choice.all_posts {
            true => self.every_post().filter(|post| &post.network_id == from).map(|post| post.id.clone()).collect(),
            false => {
                let in_from: BTreeSet<&PostId> = self.every_post().filter(|post| &post.network_id == from).map(|post| &post.id).collect();
                self.whole_threads(&choice.posts).into_iter().filter(|id| in_from.contains(id)).collect()
            }
        };
        let agents: Vec<ProfileId> = choice.agents.iter().filter(|id| self.user_profiles.iter().any(|p| &p.id == *id && p.network_id.as_ref() == Some(from))).cloned().collect();
        let documents: Vec<String> = choice.documents.iter().filter(|id| self.documents.iter().any(|doc| &doc.id == *id && &doc.network_id == from)).cloned().collect();
        let report = MoveReport { posts: posts.len(), agents: agents.len(), documents: documents.len() };
        let vault = self.db.clone().ok_or_else(no_vault)?;
        vault.move_to_network(MoveSpec { posts, documents, profiles: agents }, to)?;
        self.reload_from_vault()?;
        Ok(report)
    }

    /// Moves everything network `from` holds into network `to`.
    pub fn move_all_network_content(&mut self, from: &NetworkId, to: &NetworkId) -> Result<()> {
        self.check_move(from, to)?;
        self.db.clone().ok_or_else(no_vault)?.move_network_content(from, to)?;
        self.reload_from_vault()
    }

    fn check_move(&self, from: &NetworkId, to: &NetworkId) -> Result<()> {
        let missing = [from, to].into_iter().find(|id| !self.networks.iter().any(|network| &network.id == *id));
        match missing {
            Some(id) => Err(AppError::NetworkNotFound(id.to_string())),
            None if from == to => Err(AppError::NetworkKept(to.to_string())),
            None => Ok(()),
        }
    }

    /// `chosen` with the whole thread of each (from its root down) and their instant reposts.
    pub fn whole_threads(&self, chosen: &[PostId]) -> Vec<PostId> {
        let mut set: BTreeSet<PostId> = chosen.iter().map(|id| self.thread_root(id)).collect();
        loop {
            let joining: Vec<PostId> = self.every_post().filter(|post| !set.contains(&post.id) && joins(post, &set)).map(|post| post.id.clone()).collect();
            if joining.is_empty() {
                return set.into_iter().collect();
            }
            set.extend(joining);
        }
    }

    /// The first post of the thread `id` is in (itself when it answers nothing).
    fn thread_root(&self, id: &PostId) -> PostId {
        let mut current = id.clone();
        for _ in 0..self.posts.len() {
            match self.every_post().find(|post| post.id == current).and_then(|post| post.reply_to_id.clone()) {
                Some(parent) if self.every_post().any(|post| post.id == parent) => current = parent,
                _ => break,
            }
        }
        current
    }
}

/// Whether `post` answers a post of `set`, or is an instant repost of one.
fn joins(post: &Post, set: &BTreeSet<PostId>) -> bool {
    post.reply_to_id.as_ref().is_some_and(|parent| set.contains(parent)) || post.repost_id.as_ref().is_some_and(|target| post.content.is_empty() && set.contains(target))
}
