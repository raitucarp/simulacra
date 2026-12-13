//! A deleted network, or the removed example content, kept in the Trash as one item: the
//! networks themselves and everything they held that the app loads for every network at once
//! (posts with their reactions, vault documents, agents and the personas kept to a network).
//!
//! What is only ever read for one network at a time (review cards and their answers, learning
//! goals, tutor sessions, memory palaces, collections and the network's own Trash) stays where
//! it is, out of sight while its network is gone: it comes back with the network, and goes for
//! good when the item does.

use crate::domain::reaction::Reaction;
use crate::domain::{GroundingDocument, Network, NetworkId, Post, Profile};
use serde::{Deserialize, Serialize};

/// What a network item (or the example content) holds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrashBundle {
    /// The networks deleted with it (none when only content was taken out of them).
    pub networks: Vec<Network>,
    /// Every post, with replies, reposts, canvases, rules, publications and scheduled posts.
    pub posts: Vec<Post>,
    pub reactions: Vec<Reaction>,
    pub documents: Vec<GroundingDocument>,
    /// Agents, and personas kept to one of the networks.
    pub profiles: Vec<Profile>,
}

impl TrashBundle {
    /// Whether it holds nothing at all.
    pub fn is_empty(&self) -> bool {
        self.networks.is_empty() && self.posts.is_empty() && self.documents.is_empty() && self.profiles.is_empty()
    }

    /// Whether it holds network `id`.
    pub fn holds_network(&self, id: &NetworkId) -> bool {
        self.networks.iter().any(|network| &network.id == id)
    }

    /// The bundle with every network named `name` (case-insensitive) in `taken` renamed with the
    /// first free " (n)" ending, so a network put back never shares a name with another.
    pub fn with_free_names(mut self, taken: &[Network]) -> Self {
        let used = |name: &str, list: &[Network]| list.iter().any(|other| other.name.trim().to_lowercase() == name.trim().to_lowercase());
        for network in &mut self.networks {
            let base = network.name.clone();
            let free = (2..).map(|n| format!("{base} ({n})")).find(|name| !used(name, taken)).unwrap_or(base.clone());
            if used(&base, taken) {
                network.name = free;
            }
        }
        self
    }
}
