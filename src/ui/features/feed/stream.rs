//! Main dialectic stream: a virtualized `list()` over the cached stream rows.
//!
//! Only the rows in (and just around) the viewport are rendered. Each row reads the store
//! through a [`FeedReader`] at layout time, so the list closure owns no borrowed state.
//! P14: the column is the stream's keyboard home and the open post's card its roving stop.

use super::callbacks::{CardMode, PostCallbacks};
use super::load_more::render_load_more;
use super::params::LoadMoreCallback;
use super::stream_keys::{with_stream_keys, StreamFocus, StreamKeyCallback};
use super::threadline::compute_stream_threadline_style;
use crate::domain::{Post, PostId};
use crate::state::AppState;
use crate::theme::ThemeTokens;
use crate::ui::components::{art_state, ArtState, DevId};
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{div, list, AnyElement, App, IntoElement, ListState, ParentElement, Styled, Window};
use std::rc::Rc;

pub use super::stream_rows::StreamRows;

/// Read access to the store and theme while the list lays out its visible rows.
pub type FeedReader = Rc<dyn for<'a> Fn(&'a App) -> (&'a AppState, &'a ThemeTokens)>;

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
    /// P18: runs the empty state's "Clear filters" and "Show all" (`None`: no such buttons).
    pub on_empty: Option<super::filter::EmptyCallback>,
    /// The post open in the Thread Inspector, marked in the stream so you keep your place.
    pub inspected: Option<PostId>,
    /// U-13: failed runs, under the post they answered (new posts above the stream).
    pub failed: super::FailedRows,
    /// P14: the stream's focus handles and what its keys do (`None`: a stream without keys).
    pub keys: Option<(StreamFocus, StreamKeyCallback)>,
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
    focus: Option<StreamFocus>,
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
        let focus = self.focus.as_ref().filter(|_| inspected && self.inspected.as_ref().and_then(|id| rows.row_of(state, id)) == Some(row)).map(|focus| focus.card.clone()); // P14: the roving stop
        let card = self.callbacks.render_post(post, state, theme, CardMode { is_focused: inspected, style, selectable: true, focus, measure: None });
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
    let (empty, on_empty) = (stream.empty, stream.on_empty);
    let roots = stream.failed.render(stream.failed.roots(), theme);
    let focus = stream.keys.as_ref().map(|(focus, _)| focus.clone());
    let source = RowSource { rows: stream.rows, reader: stream.reader, callbacks, on_load_more, end: stream.end, inspected: stream.inspected, failed: stream.failed, focus };
    let body = list(stream.list, move |row, _: &mut Window, cx: &mut App| source.render(row, cx)).size_full();
    let column = div().dev_id(crate::ui::dev_ids::FEED_STREAM).relative().flex_1().w_full().min_h_0().overflow_hidden().flex().flex_col().children(roots);
    let column = column.when_some(stream.keys, |column, (focus, on_key)| with_stream_keys(column, focus, on_key));
    if is_empty {
        let key = if empty.is_filtered() { EmptyKey::NoResults } else { EmptyKey::NoPosts };
        let art = Illustration::empty(key).width(theme.art_empty_width);
        let (title, hint) = empty.text();
        let state = ArtState::titled(art, title, hint).action(empty.action(on_empty.as_ref())); // P18: the next step
        column.p(theme.panel_padding).items_center().justify_center().child(art_state(state, theme).child(crate::ui::features::docs::learn_more(crate::docs::LearnTopic::Timeline, theme)))
    } else {
        column.child(div().relative().flex_1().min_h_0().child(body).vertical_scrollbar(&scrollbar_handle))
    }
}
