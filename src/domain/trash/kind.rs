//! What a trashed item was, and the two kinds that hold a [`TrashBundle`]: a deleted network
//! and the removed example content.

use super::{short_title, TrashBundle, TrashItem, TrashPayload};
use crate::domain::NetworkId;
use jiff::Timestamp;

/// Start of the id of a removed-example-content item.
const EXAMPLES_ID_PREFIX: &str = "examples-";

/// What a trashed item was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrashKind {
    Post,
    Document,
    Network,
    Examples,
}

impl TrashKind {
    /// The stable key, as stored.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Post => "post",
            Self::Document => "document",
            Self::Network => "network",
            Self::Examples => "examples",
        }
    }
}

impl TrashItem {
    /// Network `bundle` (its first network names it), deleted at `at`; `None` without a network.
    pub fn network(bundle: TrashBundle, at: Timestamp) -> Option<Self> {
        let first = bundle.networks.first()?;
        let (id, title) = (first.id.to_string(), short_title(&first.name));
        Some(Self { id, network_id: first.id.clone(), title, deleted_at: at, payload: TrashPayload::Network { bundle } })
    }

    /// The example content `bundle`, taken out while network `from` was open, at `at` (its
    /// title is shown translated, so none is kept).
    pub fn examples(bundle: TrashBundle, from: NetworkId, at: Timestamp) -> Self {
        let id = format!("{EXAMPLES_ID_PREFIX}{}", at.as_second());
        Self { id, network_id: from, title: String::new(), deleted_at: at, payload: TrashPayload::Examples { bundle } }
    }

    /// What it was.
    pub fn kind(&self) -> TrashKind {
        match self.payload {
            TrashPayload::Post { .. } => TrashKind::Post,
            TrashPayload::Document { .. } => TrashKind::Document,
            TrashPayload::Network { .. } => TrashKind::Network,
            TrashPayload::Examples { .. } => TrashKind::Examples,
        }
    }

    /// Whether it was a post.
    pub fn is_post(&self) -> bool {
        self.kind() == TrashKind::Post
    }

    /// Whether it holds a bundle (a network or the example content): such an item is listed in
    /// every network's Trash.
    pub fn is_bundle(&self) -> bool {
        self.bundle().is_some()
    }

    /// What a network item or the example content holds.
    pub fn bundle(&self) -> Option<&TrashBundle> {
        match &self.payload {
            TrashPayload::Network { bundle } | TrashPayload::Examples { bundle } => Some(bundle),
            _ => None,
        }
    }

    /// The stable key of its kind, as stored.
    pub fn kind_key(&self) -> &'static str {
        self.kind().key()
    }
}
