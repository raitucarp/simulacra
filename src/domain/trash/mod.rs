//! The Trash (U-09): a deleted post or vault document is kept whole for [`KEEP_DAYS`] days, so
//! it can be put back as it was; after that it is deleted for good, with what was kept about
//! it (earlier versions, its place in the meaning index, its reactions).
//!
//! Thirty days is the period people already know from other trash bins (mail, cloud drives,
//! phone photo albums): long enough to notice a mistake after a holiday, short enough that
//! something deleted on purpose does not linger on the disk for months.
//!
//! An item leaves the posts or documents it came from, so the feed, search, the graph,
//! agents' context and exports never see it; only the Trash lists it.

#[cfg(test)]
mod tests;
mod bundle; mod kind; // a deleted network, or the removed example content; what an item was

pub use bundle::TrashBundle; pub use kind::TrashKind;

use crate::domain::reaction::Reaction;
use crate::domain::{GroundingDocument, NetworkId, Post};
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

/// Days an item stays in the Trash before it is deleted for good.
pub const KEEP_DAYS: i64 = 30;
/// Characters of a post's text kept as its title in the Trash.
const TITLE_CHARS: usize = 120;
const SECONDS_PER_DAY: i64 = 86_400;

/// `text` as a title: whole when short, else cut after the last whole word that fits, with "…".
pub(super) fn short_title(text: &str) -> String {
    if text.chars().count() <= TITLE_CHARS {
        return text.to_string();
    }
    let cut: String = text.chars().take(TITLE_CHARS).collect();
    let words = cut.rfind(char::is_whitespace).filter(|at| *at > 0).map_or(cut.as_str(), |at| &cut[..at]);
    let words = words.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ':' | '.' | '-'));
    format!("{words}…")
}

/// What a trashed item holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TrashPayload {
    /// A post with its instant reposts (deleted with it) and the reactions it had.
    Post { posts: Vec<Post>, reactions: Vec<Reaction> },
    /// A vault document with its catalogue record.
    Document { document: GroundingDocument },
    /// A deleted network with everything it held.
    Network { bundle: TrashBundle },
    /// The example content that came with the app, taken out at once.
    Examples { bundle: TrashBundle },
}

/// One item in the Trash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrashItem {
    /// The id of the post or document it was.
    pub id: String,
    pub network_id: NetworkId,
    /// What the Trash shows: a post's first line, a document's title.
    pub title: String,
    pub deleted_at: Timestamp,
    pub payload: TrashPayload,
}

impl TrashItem {
    /// `posts` (the post first, then its instant reposts) and their reactions, deleted at `at`.
    pub fn post(posts: Vec<Post>, reactions: Vec<Reaction>, at: Timestamp) -> Option<Self> {
        let first = posts.first()?;
        let line = first.content.lines().find(|line| !line.trim().is_empty()).unwrap_or_default();
        let title = short_title(&crate::domain::post::readable_line(line));
        Some(Self { id: first.id.to_string(), network_id: first.network_id.clone(), title, deleted_at: at, payload: TrashPayload::Post { posts, reactions } })
    }

    /// `document`, deleted at `at`.
    pub fn document(document: GroundingDocument, at: Timestamp) -> Self {
        Self { id: document.id.clone(), network_id: document.network_id.clone(), title: short_title(&document.title), deleted_at: at, payload: TrashPayload::Document { document } }
    }


    /// When it is deleted for good.
    pub fn purge_at(&self) -> Timestamp {
        self.deleted_at.checked_add(SignedDuration::from_hours(KEEP_DAYS * 24)).unwrap_or(Timestamp::MAX)
    }

    /// Whether its time in the Trash is over at `now`.
    pub fn is_expired(&self, now: Timestamp) -> bool {
        self.purge_at() <= now
    }

    /// Whole days left before it is deleted for good (at least one while it is kept).
    pub fn days_left(&self, now: Timestamp) -> i64 {
        let seconds = self.purge_at().as_second() - now.as_second();
        ((seconds + SECONDS_PER_DAY - 1) / SECONDS_PER_DAY).max(1)
    }
}

/// `items` newest first.
pub fn newest_first(mut items: Vec<TrashItem>) -> Vec<TrashItem> {
    items.sort_by_key(|item| std::cmp::Reverse(item.deleted_at));
    items
}
