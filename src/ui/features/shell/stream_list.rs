//! The virtualized main stream's state: cached listing, `ListState` and the row identities
//! used to splice only what changed (so scroll position survives new posts and load-more).

use super::consts::STREAM_LIST_OVERDRAW;
use super::feed_budget::FeedBudget;
use super::view::AppView;
use super::stream_splice::{changed_range, RowKey};
use crate::domain::PostId;
use crate::state::{AppState, FeedRanking, FeedTab, StreamCache};
use crate::theme::ThemeTokens;
use crate::ui::features::feed::{FeedReader, StreamFocus, StreamInputs, StreamKeyCallback, StreamRows};
use gpui_kit::{px, App, Entity, FocusHandle, ListAlignment, ListOffset, ListState, Pixels, Window};
use std::rc::Rc;

/// Cached rows of the main stream and the list state that virtualizes them.
pub struct StreamList {
    cache: StreamCache,
    list: ListState,
    rows: StreamRows,
    keys: Vec<RowKey>,
    /// The trimmed search the rows were last listed for (the chip above the stream names it).
    query: String,
    /// P14: the column's and the open card's focus handles.
    focus: StreamFocus,
}

impl StreamList {
    pub fn new(cx: &mut App) -> Self {
        Self {
            cache: StreamCache::default(),
            list: ListState::new(0, ListAlignment::Top, px(STREAM_LIST_OVERDRAW)),
            rows: StreamRows::default(),
            keys: Vec::new(),
            query: String::new(),
            focus: StreamFocus::new(cx),
        }
    }
}

impl StreamList {
    /// Brings the rows up to date with the store (ordered by `ranking` when given), splicing
    /// the list where rows changed.
    /// Under a daily `budget` (N4, never while searching) only what it allows is listed; returns
    /// the shown posts that count against it.
    pub fn sync(&mut self, state: &AppState, tab: FeedTab, query: &str, limit: usize, ranking: Option<&FeedRanking>, budget: FeedBudget<'_>) -> Vec<PostId> {
        let (positions, rebuilt) = self.cache.ranked_positions(state, tab, query, ranking);
        if self.query != query.trim() {
            self.query = query.trim().to_string();
        }
        let (rows, counted) = budget.rows(state, positions, limit, !query.trim().is_empty());
        if !rebuilt && rows == self.rows {
            return counted;
        }
        let keys: Vec<RowKey> = (0..rows.row_count()).map(|row| rows.post(state, row).map(|post| post.id.clone()).or_else(|| rows.ends_with_card().then(super::feed_budget::end_row_key))).collect();
        let (start, old_end, count) = changed_range(&self.keys, &keys);
        if start != old_end || count > 0 {
            self.list.splice(start..old_end, count);
        }
        self.rows = rows;
        self.keys = keys;
        counted
    }

    /// The rows as of the last [`Self::sync`].
    pub fn rows(&self) -> &StreamRows {
        &self.rows
    }

    /// The search the stream was last listed for, trimmed (empty: no search).
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Scrolls so that `row` sits at the top of the stream.
    pub fn scroll_to_row(&self, row: usize) {
        self.list.scroll_to(ListOffset { item_ix: row, offset_in_item: Pixels::ZERO });
    }

    /// P14: scrolls just enough to show `row` whole.
    pub fn reveal_row(&self, row: usize) {
        self.list.scroll_to_reveal_item(row);
    }

    /// P14: the first row in view.
    pub fn top_row(&self) -> usize {
        self.list.logical_scroll_top().item_ix
    }

    /// P17: where the stream is scrolled to, and scrolling back there.
    pub fn scroll_top(&self) -> ListOffset {
        self.list.logical_scroll_top()
    }

    pub fn scroll_to(&self, offset: ListOffset) {
        self.list.scroll_to(offset);
    }

    /// P14: the stream's focus handles.
    pub fn focus(&self) -> &StreamFocus {
        &self.focus
    }

    /// P14: where the keyboard goes when the focused element vanished from inside the stream
    /// (the open card scrolled out of the list): the column, while it is still drawn.
    pub fn restore_target(&self, window: &Window, cx: &App) -> Option<FocusHandle> {
        window.focus_lost_restore_target(cx).filter(|target| *target == self.focus.column)
    }

    /// Forgets measured row heights (after a theme change resizes the cards).
    pub fn remeasure(&self) {
        self.list.remeasure();
    }

    /// How many times the listing was recomputed.
    pub fn builds(&self) -> usize {
        self.cache.builds()
    }

    /// Inputs of the feed's virtualized stream, reading the store through `view`.
    pub fn inputs(&self, view: &Entity<AppView>) -> StreamInputs {
        let keys = Some((self.focus.clone(), on_key(view.clone())));
        StreamInputs { list: self.list.clone(), rows: self.rows.clone(), reader: reader(view.clone()), end: None, empty: Default::default(), on_empty: None, inspected: None, failed: Default::default(), keys }
    }
}

fn read_view<'a>(view: &Entity<AppView>, cx: &'a App) -> (&'a AppState, &'a ThemeTokens) {
    let this = view.read(cx);
    (&this.state, &this.theme)
}

fn reader(view: Entity<AppView>) -> FeedReader {
    Rc::new(move |cx| read_view(&view, cx))
}

/// P14: the stream keys, run by the shell.
fn on_key(view: Entity<AppView>) -> StreamKeyCallback {
    Rc::new(move |key, window, cx| view.update(cx, |this, cx| this.on_stream_key(key, window, cx)))
}

