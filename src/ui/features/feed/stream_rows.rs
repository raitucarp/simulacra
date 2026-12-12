//! The windowed rows of the main stream: which posts it shows, in which order, and what ends it.

use crate::domain::{Post, PostId};
use crate::state::AppState;
use std::rc::Rc;

/// Windowed stream rows: store positions in display order and how many are shown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamRows {
    /// Store positions of every matching post, in display order.
    pub positions: Rc<[usize]>,
    /// Number of posts shown before the load-more row.
    pub shown: usize,
    /// N4: the day's budget is spent, so the feed ends with the closing card.
    pub ended: bool,
}

impl StreamRows {
    /// Windows `positions` to at most `limit` posts.
    pub fn new(positions: Rc<[usize]>, limit: usize) -> Self {
        let shown = limit.min(positions.len());
        Self { positions, shown, ended: false }
    }

    /// Whether a load-more row follows the shown posts.
    pub fn has_more(&self) -> bool {
        self.shown < self.positions.len()
    }

    /// Number of list rows (shown posts plus the load-more row or the closing card).
    pub fn row_count(&self) -> usize {
        self.shown + usize::from(self.has_more() || self.ended)
    }

    /// Whether the closing card ends the rows (N4): the budget is spent and nothing more loads.
    pub fn ends_with_card(&self) -> bool {
        self.ended && !self.has_more()
    }

    /// The post at display `row`, if it is a shown post.
    pub fn post<'a>(&self, state: &'a AppState, row: usize) -> Option<&'a Post> {
        (row < self.shown).then(|| self.positions.get(row)).flatten().and_then(|&idx| state.posts.get(idx))
    }

    /// P14: the first shown row whose post is `id`, or an instant repost of it (the row the
    /// stream marks as open, and the one the keyboard stands on).
    pub fn row_of(&self, state: &AppState, id: &PostId) -> Option<usize> {
        (0..self.shown).find(|&row| self.post(state, row).is_some_and(|post| post.id == *id || post.action_target_id() == id))
    }
}
