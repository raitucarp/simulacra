//! P14 (U-23): the stream's keys, run on the post the keyboard stands on (the one open in the
//! inspector): move to the next or previous post, open its thread, reply, like. The stream
//! stays one Tab stop: keyboard focus arriving anywhere inside it lands on that post's card.

use super::super::feed_state::FeedState;
use super::super::view::AppView;
use crate::domain::PostId;
use crate::state::NavigationTab;
use crate::ui::features::feed::StreamKey;
use gpui_kit::*;

impl AppView {
    /// Runs a stream key (the stream itself handles leaving it and the post menu).
    pub(crate) fn on_stream_key(&mut self, key: StreamKey, window: &mut Window, cx: &mut Context<Self>) {
        match (key, self.stream_post()) {
            (StreamKey::Next, _) => self.step_stream(1, window, cx),
            (StreamKey::Previous, _) => self.step_stream(-1, window, cx),
            (StreamKey::Open, Some(id)) => self.open_stream_post(id, window, cx),
            (StreamKey::Reply, Some(id)) => self.reply_to_post(id, window, cx),
            (StreamKey::Like, Some(id)) => self.like_post(id, window, cx),
            _ => {}
        }
    }

    /// The row the keyboard stands on: the open post's, when the stream shows it.
    fn stream_row(&self) -> Option<usize> {
        let selected = self.feed.selected_thread_post_id.as_ref()?;
        self.feed.stream.rows().row_of(&self.state, selected)
    }

    /// The open post, when the stream shows it.
    fn stream_post(&self) -> Option<PostId> {
        self.stream_row().and(self.feed.selected_thread_post_id.clone())
    }

    /// Moves to the post `delta` rows away (to the first row in view when none is open),
    /// loading more past the last one, or on to the closing card's answer field (N4).
    fn step_stream(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self.feed.stream.rows().clone();
        let target = match self.stream_row() {
            Some(row) => row.checked_add_signed(delta),
            None => Some(self.feed.stream.top_row()),
        };
        let Some(row) = target else { return };
        if row < rows.shown {
            self.stand_on_row(row, window, cx);
        } else if rows.has_more() {
            self.load_more_posts(window, cx);
            cx.defer_in(window, move |this, window, cx| {
                this.sync_stream(cx);
                this.stand_on_row(row, window, cx);
            });
        } else if rows.ends_with_card() && self.feed.day.answer.is_none() {
            self.feed.learned_input.update(cx, |input, cx| input.focus(window, cx));
        }
    }

    /// Opens the post at `row` in the inspector (quietly: moving is not a visit for Recent),
    /// scrolls it into view and puts the keyboard on its card.
    fn stand_on_row(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(post) = self.feed.stream.rows().post(&self.state, row) else { return };
        let id = self.state.action_target(&post.id);
        if self.feed.selected_thread_post_id.as_ref() != Some(&id) {
            self.feed.inspector_expanded = false;
        }
        self.history.arrival = Some(crate::ui::features::history::Arrival::Quiet); // P17: a step is not a place of its own
        self.feed.selected_thread_post_id = Some(id);
        self.feed.stream.reveal_row(row);
        window.focus(&self.feed.stream.focus().card, cx);
        cx.notify();
    }

    /// Enter: opens the thread of the post the keyboard stands on, with every reply shown.
    fn open_stream_post(&mut self, id: PostId, window: &mut Window, cx: &mut Context<Self>) {
        self.select_post(id, window, cx);
        self.feed.inspector_expanded = true;
        cx.notify();
    }

    /// Keyboard focus arriving in the stream from outside (Tab, Shift+Tab) goes to its post.
    pub(in crate::ui::features::shell) fn stream_focus_in(feed: &FeedState, window: &mut Window, cx: &mut Context<Self>) -> Subscription {
        cx.on_focus_in(&feed.stream.focus().column, window, |this, window, cx| {
            if window.last_input_was_keyboard() {
                this.enter_stream(window, cx); // an empty stream keeps its own stops (the empty state's link)
            }
        })
    }

    /// Puts the keyboard on the open post's card, or on the first post in view when the open
    /// thought is not in the stream; false when the stream shows no post.
    fn enter_stream(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.feed.stream.focus().card.is_focused(window) {
            return true;
        }
        let row = self.stream_row().unwrap_or_else(|| self.feed.stream.top_row());
        let shows = row < self.feed.stream.rows().shown;
        if shows {
            self.stand_on_row(row, window, cx);
        }
        shows
    }

    /// The palette's "Go to the posts": the Timeline, with the keyboard on its open post.
    pub(crate) fn focus_posts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.active_tab != NavigationTab::Timeline {
            self.select_nav(NavigationTab::Timeline, window, cx);
        }
        self.sync_stream(cx);
        if !self.enter_stream(window, cx) {
            window.focus(&self.feed.stream.focus().column, cx);
        }
    }
}
