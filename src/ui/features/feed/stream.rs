//! Main dialectic stream: a virtualized `list()` over the cached stream rows.
//!
//! Only the rows in (and just around) the viewport are rendered. Each row reads the store
//! through a [`FeedReader`] at layout time, so the list closure owns no borrowed state.

use super::callbacks::{CardMode, PostCallbacks};
use super::load_more::render_load_more;
use super::params::LoadMoreCallback;
use super::threadline::compute_stream_threadline_style;
use crate::domain::{Post, PostId};
use crate::state::AppState;
use crate::theme::ThemeTokens;
use crate::ui::components::{art_state, ArtState};
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{div, list, AnyElement, App, IntoElement, ListState, ParentElement, Styled, Window};
use std::rc::Rc;

/// Read access to the store and theme while the list lays out its visible rows.
pub type FeedReader = Rc<dyn for<'a> Fn(&'a App) -> (&'a AppState, &'a ThemeTokens)>;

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
}

/// The virtualized stream's state and row source, supplied by the shell.
#[derive(Clone)]
pub struct StreamInputs {
    pub list: ListState,
    pub rows: StreamRows,
    pub reader: FeedReader,
    /// N4: what the closing card shows and does (`None`: a card without the answer field).
    pub end: Option<super::end_card::EndCard>,
    /// Why the stream would be empty (a tag, a search, a day, a tab or an empty network).
    pub empty: super::filter::EmptyCause,
    /// The post open in the Thread Inspector, marked in the stream so you keep your place.
    pub inspected: Option<PostId>,
    /// U-13: failed runs, under the post they answered (new posts above the stream).
    pub failed: super::FailedRows,
}

/// Everything a stream row is rendered from, owned by the list's row closure.
struct RowSource {
    rows: StreamRows,
    reader: FeedReader,
    callbacks: PostCallbacks,
    on_load_more: Option<Rc<LoadMoreCallback>>,
    end: Option<super::end_card::EndCard>,
    inspected: Option<PostId>,
    failed: super::FailedRows,
}

impl RowSource {
    /// Renders stream `row`: a post card (with its threadline joins) or the load-more trigger.
    fn render(&self, row: usize, cx: &App) -> AnyElement {
        let (rows, (state, theme)) = (&self.rows, (self.reader)(cx));
        let Some(post) = rows.post(state, row) else {
            return match rows.ends_with_card() {
                true => super::end_card::render_end_card(state.preferences().writing.feed_budget, self.end.as_ref(), theme), // N4
                false => render_load_more(rows.shown, rows.positions.len(), theme, self.on_load_more.clone()),
            };
        };
        let neighbours: Vec<&Post> = [row.checked_sub(1), Some(row), Some(row + 1)]
            .into_iter()
            .flatten()
            .filter_map(|r| rows.post(state, r))
            .collect();
        let style = compute_stream_threadline_style(&neighbours, usize::from(row > 0));
        let inspected = self.inspected.as_ref().is_some_and(|id| *id == post.id || id == post.action_target_id());
        let card = self.callbacks.render_post(post, state, theme, CardMode { is_focused: inspected, style, selectable: true });
        let card = if inspected { mark_inspected(card, theme) } else { card };
        div().w_full().child(card).children(self.failed.render(self.failed.under(&post.id), theme)).into_any_element()
    }
}

/// The card open in the inspector: the elevated surface plus an accent bar down its leading
/// edge, so the mark does not rest on colour alone.
fn mark_inspected(card: AnyElement, theme: &ThemeTokens) -> AnyElement {
    let bar = div().absolute().top_0().bottom_0().left_0().w(theme.nav_active_bar_width).bg(theme.border_selected);
    div().relative().w_full().child(card).child(bar).into_any_element()
}

/// Virtualized stream body with an empty state that names why it is empty.
pub(crate) fn render_stream_list(
    stream: StreamInputs,
    callbacks: PostCallbacks,
    on_load_more: Option<Rc<LoadMoreCallback>>,
    theme: &ThemeTokens,
) -> impl IntoElement {
    let is_empty = stream.rows.row_count() == 0;
    let scrollbar_handle = stream.list.clone();
    let empty = stream.empty;
    let roots = stream.failed.render(stream.failed.roots(), theme);
    let source = RowSource { rows: stream.rows, reader: stream.reader, callbacks, on_load_more, end: stream.end, inspected: stream.inspected, failed: stream.failed };
    let body = list(stream.list, move |row, _: &mut Window, cx: &mut App| source.render(row, cx)).size_full();
    let column = div().relative().flex_1().w_full().min_h_0().overflow_hidden().flex().flex_col().children(roots);
    if is_empty {
        let key = if empty.is_filtered() { EmptyKey::NoResults } else { EmptyKey::NoPosts };
        let art = Illustration::empty(key).width(theme.art_empty_width);
        let (title, hint) = empty.text();
        let state = ArtState::titled(art, title, hint);
        column.p(theme.panel_padding).items_center().justify_center().child(art_state(state, theme).child(crate::ui::features::docs::learn_more(crate::docs::LearnTopic::Timeline, theme)))
    } else {
        column.child(div().relative().flex_1().min_h_0().child(body).vertical_scrollbar(&scrollbar_handle))
    }
}
