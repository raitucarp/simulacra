//! Timeline state of the shell: thread selection, feed window and the feed's inputs.

use super::consts::COMPOSER_ROWS;
use super::stream_list::StreamList;
use super::view::AppView;
use crate::domain::{PostId, ProfileId};
use crate::domain::drafts::DraftPlace;
use crate::state::{AppState, FeedTab};
use crate::ui::features::composer::PostComposerView;
use crate::ui::features::feed::DEFAULT_FEED_WINDOW_SIZE;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::*;
use rust_i18n::t;

/// Feed selection, stream tab and scroll, plus the inline composer and search inputs.
pub struct FeedState {
    pub selected_thread_post_id: Option<PostId>,
    pub custom_feed_profile_id: Option<ProfileId>,
    pub feed_visible_count: usize,
    /// Active stream tab ("For you" / "Dialectic").
    pub feed_tab: FeedTab,
    /// Whether the inspector shows every reply instead of the collapsed preview.
    pub inspector_expanded: bool,
    /// Virtualized main stream (cached rows + list state, used to bring posts into view).
    pub stream: StreamList,
    pub composer_input: Entity<TextareaState>,
    pub composer_view: Entity<PostComposerView>,
    pub search_input: Entity<InputState>,
    /// N4: what the feed showed today against its daily budget.
    pub day: crate::domain::finite_feed::FeedDay,
    /// N4: the closing card's one-line answer.
    pub learned_input: Entity<InputState>,
    /// The interface language the inputs' placeholders were written in.
    pub labels: crate::i18n::Language,
}

impl FeedState {
    pub(super) fn new(state: &AppState, window: &mut Window, cx: &mut Context<AppView>) -> Self {
        let (min_rows, max_rows) = COMPOSER_ROWS;
        let composer_placeholder = t!("composer.placeholder").to_string();
        let kept = state.saved_draft(&DraftPlace::Quick).and_then(|draft| draft.body_as::<String>()).unwrap_or_default(); // U-02: the quick box keeps its text
        let composer_input = cx.new(|cx| {
            let mut input = TextareaState::new(window, cx).placeholder(composer_placeholder).auto_grow(min_rows, max_rows);
            input.set_value(kept, window, cx);
            input
        });
        let search_placeholder = t!("sidebar.search_placeholder").to_string();
        let search_input = cx.new(|cx| InputState::new(window, cx).placeholder(search_placeholder));
        let composer_view = Self::composer_view(state, composer_input.clone(), window, cx);
        Self {
            selected_thread_post_id: None,
            custom_feed_profile_id: None,
            feed_visible_count: DEFAULT_FEED_WINDOW_SIZE,
            feed_tab: FeedTab::default(),
            inspector_expanded: false,
            stream: StreamList::default(),
            composer_input,
            composer_view,
            search_input,
            day: super::feed_budget::load_feed_day(state.db.as_ref()),
            learned_input: cx.new(|cx| InputState::new(window, cx).placeholder(t!("feed.end.placeholder").to_string())),
            labels: state.preferences().general.language,
        }
    }

    /// Rewrites the inputs' placeholders in `language` (the interface language changed).
    pub(super) fn relabel(&mut self, language: crate::i18n::Language, window: &mut Window, cx: &mut Context<AppView>) {
        if self.labels == language {
            return;
        }
        self.labels = language;
        self.composer_input.update(cx, |input, cx| input.set_placeholder(t!("composer.placeholder").to_string(), window, cx));
        self.search_input.update(cx, |input, cx| input.set_placeholder(t!("sidebar.search_placeholder").to_string(), window, cx));
        self.learned_input.update(cx, |input, cx| input.set_placeholder(t!("feed.end.placeholder").to_string(), window, cx));
    }

    /// The isolated inline composer view, submitting through [`AppView::submit_post_content`].
    fn composer_view(
        state: &AppState,
        composer_input: Entity<TextareaState>,
        window: &mut Window,
        cx: &mut Context<AppView>,
    ) -> Entity<PostComposerView> {
        let entity_self = cx.entity().clone();
        let shell = cx.entity().downgrade();
        let profile = state.current_profile().cloned();
        let theme = state.theme_tokens.clone();
        cx.new(|cx| {
            let on_submit = move |content: String, window: &mut Window, cx: &mut App| {
                entity_self.update(cx, |this, cx| this.submit_post_content(&content, window, cx))
            };
            let mut view = PostComposerView::new(profile, composer_input, theme, on_submit, window, cx);
            view.on_autosave(move |text, cx| {
                let _ = shell.update(cx, |this, _| this.keep_quick_draft(text)); // U-02
            });
            view
        })
    }

    /// N4: Enter in the closing card's field posts the answer.
    pub(super) fn subscribe_answer(&self, window: &mut Window, cx: &mut Context<AppView>) -> Subscription {
        cx.subscribe_in(&self.learned_input, window, |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.answer_feed_day(window, cx);
            }
        })
    }

    /// Resets the feed window whenever the search query changes.
    pub(super) fn subscribe_search(&self, cx: &mut Context<AppView>) -> Subscription {
        cx.subscribe(&self.search_input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.feed.feed_visible_count = DEFAULT_FEED_WINDOW_SIZE;
                cx.notify();
            }
        })
    }
}
