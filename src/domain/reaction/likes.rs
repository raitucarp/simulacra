//! Likes per profile (U-60): each persona likes a post on its own, so switching persona shows
//! that persona's heart. A like is stored as a `post_reactions` row under [`LIKE`], so it goes
//! wherever reactions go (the Trash, network moves, a deleted post's rows); in memory the
//! [`ReactionBook`] keeps likes apart, and every reaction view (chips, totals, what an agent
//! gave) leaves them out.

use super::{Reaction, ReactionBook};
use crate::domain::{PostId, ProfileId};
use jiff::Timestamp;

/// The key a like is stored under. Not an emoji: [`super::normalize_emoji`] refuses ASCII
/// words, so no reaction can be stored under it.
pub const LIKE: &str = "like";

impl Reaction {
    /// Whether this row is a like rather than an emoji reaction or claps.
    pub fn is_like(&self) -> bool {
        self.emoji == LIKE
    }
}

impl ReactionBook {
    /// Whether `profile` likes `post`.
    pub fn liked_by(&self, post: &PostId, profile: &ProfileId) -> bool {
        self.likes.get(post).is_some_and(|rows| rows.iter().any(|row| row.profile_id == *profile))
    }

    /// `profile` likes `post`, or takes its like back; the row as it now stands (count zero
    /// when taken back), ready to be saved.
    pub fn toggle_like(&mut self, post: &PostId, profile: &ProfileId, at: Timestamp) -> Reaction {
        let row = Reaction { post_id: post.clone(), profile_id: profile.clone(), emoji: LIKE.to_string(), count: 1, updated_at: at };
        let rows = self.likes.entry(post.clone()).or_default();
        let changed = match rows.iter().position(|kept| kept.profile_id == *profile) {
            Some(index) => Reaction { count: 0, updated_at: at, ..rows.remove(index) },
            None => {
                rows.push(row.clone());
                row
            }
        };
        if rows.is_empty() {
            self.likes.remove(post);
        }
        changed
    }

    /// Every like row of every post.
    pub fn like_rows(&self) -> impl Iterator<Item = &Reaction> {
        self.likes.values().flatten()
    }

    /// Every stored row: reactions, claps and likes.
    pub fn all_rows(&self) -> impl Iterator<Item = &Reaction> {
        self.rows().chain(self.like_rows())
    }

    /// Replaces (or, with a zero count, removes) one like row.
    pub(super) fn put_like(&mut self, row: Reaction) {
        let rows = self.likes.entry(row.post_id.clone()).or_default();
        rows.retain(|kept| kept.profile_id != row.profile_id);
        let post = row.post_id.clone();
        if row.count > 0 {
            rows.push(row);
        }
        if rows.is_empty() {
            self.likes.remove(&post);
        }
    }
}
