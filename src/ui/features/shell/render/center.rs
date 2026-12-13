//! Center column: the main feed (timeline), the Knowledge Vault, the Mind Graph or the agent workspace.

use super::super::binder::Binder;
use super::super::view::AppView;
use crate::state::NavigationTab;
use crate::ui::features::day_filter::{filter_chip_row, render_day_filter_chip};
use crate::ui::features::feed::filter::{render_stream_filter_chip, EmptyCause, StreamFilter};
use crate::ui::features::feed::inspector_outline::InspectorView;
use crate::ui::features::feed::{render_main_feed, FeedParams};
use crate::ui::features::history::render_results_chip;
use crate::ui::responsive::LayoutClass;
use gpui_kit::*;
use std::rc::Rc;

impl AppView {
    /// The Agent Forge while it is open, the roster while a lab tab is active, the Mind Graph
    /// view on its tab, otherwise the main feed.
    pub(super) fn center_screen(&self, bind: &Binder, class: LayoutClass) -> AnyElement {
        if let Some(session) = &self.forge {
            session.view.clone().into_any_element()
        } else if self.workspaces.welcome {
            self.workspace_welcome(bind) // workspaces: the first visit, or no place yet
        } else if self.is_lab_tab() {
            self.agent_workspace(bind).into_any_element()
        } else if self.state.active_tab == NavigationTab::MindGraph {
            self.graph.panel.clone().into_any_element()
        } else if self.state.active_tab == NavigationTab::Knowledge {
            self.knowledge_page(bind)
        } else if self.state.active_tab == NavigationTab::Review {
            self.review.panel.clone().into_any_element()
        } else if self.state.active_tab == NavigationTab::Insights {
            self.insights.panel.clone().into_any_element()
        } else if self.state.active_tab == NavigationTab::Journal {
            self.journal.panel.clone().into_any_element()
        } else if self.state.active_tab == NavigationTab::Journey {
            self.journey.panel.clone().into_any_element() // WS4
        } else if self.state.active_tab == NavigationTab::Arena {
            self.arena.panel.clone().into_any_element()
        } else if let Some(page) = self.place_page(bind) {
            page
        } else {
            self.filtered_feed(bind, class).into_any_element()
        }
    }

    /// The places with a page of their own (a research canvas and the alchemist's bench draw on a board), or `None` for the feed.
    fn place_page(&self, bind: &Binder) -> Option<AnyElement> {
        Some(match self.state.active_tab {
            NavigationTab::Tasks => self.tasks_page(bind), // D9
            NavigationTab::Rules => self.rules_page(bind), // if-then posts
            NavigationTab::Canvas => self.canvas_page(), // research canvases
            NavigationTab::Alchemy => self.alchemy_page(),
            NavigationTab::Publications => self.publish_page(bind), // publications
            NavigationTab::Versions => self.versions_page(bind), // immutable posts
            NavigationTab::Frames if self.frames.board.is_none() => self.frames_page(bind), // a board opened here shows like on the timeline
            NavigationTab::TextStudio => self.studio_page(bind), // the Text studio place
            NavigationTab::Search => self.search_page(bind), // Q4
            NavigationTab::Docs => self.docs_page(), // WS6
            _ => return None,
        })
    }

    /// The main feed, topped by a chip for each filter narrowing it: "Showing <date> ×" for a
    /// day, "Tagged #tag ×" (or "Matching “words” ×") for a search.
    fn filtered_feed(&self, bind: &Binder, class: LayoutClass) -> impl IntoElement {
        let day = self.state.feed_day_filter.filter(|_| self.state.active_tab == NavigationTab::Timeline);
        let day_chip = day.map(|day| render_day_filter_chip(day, bind.boxed_act(Self::clear_day_filter), &self.theme).into_any_element());
        let search = StreamFilter::of(self.feed.stream.query()).map(|filter| render_stream_filter_chip(&filter, bind.boxed_act(Self::clear_stream_filter), &self.theme));
        let results = self.history.places.came_from_search().then(|| render_results_chip(bind.boxed_act(Self::go_back))); // P17: "← Results"
        let chip = filter_chip_row(results.into_iter().chain(day_chip).chain(search).collect(), &self.theme);
        div()
            .size_full()
            .flex()
            .flex_col()
            .children(chip)
            .child(div().flex_1().min_h_0().w_full().child(self.main_feed(bind, class)))
    }

    fn main_feed(&self, bind: &Binder, layout: LayoutClass) -> impl IntoElement {
        let custom_profile = self
            .feed
            .custom_feed_profile_id
            .as_ref()
            .and_then(|id| self.state.user_profiles.iter().find(|p| &p.id == id));
        let (reply_entity, learn_entity) = (bind.entity().clone(), bind.entity().clone());
        render_main_feed(FeedParams {
            state: &self.state,
            custom_profile,
            selected_post_id: self.feed.selected_thread_post_id.clone(),
            composer: self.feed.composer_view.clone(),
            theme: &self.theme,
            feed_tab: self.feed.feed_tab,
            inspector_expanded: self.feed.inspector_expanded, layout,
            stream: crate::ui::features::feed::StreamInputs { end: Some(self.end_card(&bind)), empty: EmptyCause::of(self.feed.stream.query(), self.state.feed_day_filter, self.feed.feed_tab, self.state.current_network_posts().next().is_some()), on_empty: Some(Rc::new(bind.with(Self::on_empty_stream))), failed: self.failed_rows(&bind), ..self.feed.stream.inputs(bind.entity()) }, // N4; U-13; P18
            on_load_more: Some(bind.boxed_act(Self::load_more_posts)),
            on_select_feed_tab: bind.boxed(Self::select_feed_tab),
            on_toggle_replies: bind.boxed_act(Self::toggle_inspector_replies),
            on_select_post: bind.boxed(Self::select_post),
            on_like_post: bind.boxed(Self::like_post),
            on_reply_post: Box::new(move |post_id, _author_handle: &str, window, cx| {
                reply_entity.update(cx, |this, cx| this.reply_to_post(post_id, window, cx));
            }),
            on_repost_post: bind.boxed(Self::repost_post), on_quote_post: bind.boxed(Self::quote_post),
            on_delete_post: bind.boxed(Self::delete_post),
            on_find_similar_post: bind.boxed(Self::find_similar_post),
            on_learn_post: Box::new(move |post_id, kind, window, cx| learn_entity.update(cx, |this, cx| this.learn_post_menu(post_id, kind, window, cx))),
            learning_posts: self.learning_posts(),
            on_open_tag: Rc::new(bind.with(|this, tag: String, window, cx| this.search_topic(&tag, window, cx))),
            on_open_wikilink: Rc::new(bind.with(Self::open_wikilink)),
            on_open_source: Rc::new(bind.with(Self::open_source)),
            on_open_media: Rc::new(bind.with(Self::open_lightbox)), on_relink_file: Rc::new(bind.with(Self::relink_file)), // L11: relink a moved file
            on_cycle_profile: bind.boxed_act(Self::cycle_profile),
            on_run_command: Rc::new(bind.with(Self::run_command)),
            on_post_action: Self::post_action_callback(bind), credence: Some(self.credence_source(bind)), data: Some(self.data_source(bind)), reactions: Some(self.reaction_source(bind)), locks: Some(self.lock_source(bind)), code: self.code_actions(bind), // X4, P5
            inspector: InspectorView { argument: Some(self.thinking.argument.clone()), mode: self.inspector_view_mode(), agents: Some(self.agents_status()), ..self.inspector.view() }, // W8; P18
            on_inspector: Rc::new(bind.with(Self::run_inspector_command)), discovery: self.feed_discovery(bind), board: self.frame_board(bind), // frames
        })
    }
}
