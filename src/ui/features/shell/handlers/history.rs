//! P17 (U-45): Back and Forward. Every frame notes the place on screen (the screen, its
//! workspace and what is open on it) and how it is left (the stream's scroll, the docs page),
//! so any way of going somewhere is remembered without each one saying so.

use super::super::view::AppView;
use crate::state::NavigationTab;
use crate::ui::features::history::{Arrival, Details, Focus, Place};
use gpui_kit::*;

impl AppView {
    /// The place on screen.
    pub(in crate::ui::features::shell) fn current_place(&self, cx: &App) -> Place {
        let tab = self.state.active_tab;
        let focus = match tab {
            NavigationTab::Timeline => self.feed.selected_thread_post_id.clone().map_or(Focus::None, Focus::Thread),
            NavigationTab::Knowledge => self.vault.panel.read(cx).open_documents().into_iter().next().map_or(Focus::None, Focus::Document),
            NavigationTab::Canvas => self.canvas.as_ref().and_then(|host| host.open.clone()).map_or(Focus::None, Focus::Canvas),
            _ => Focus::None,
        };
        Place { tab, workspace: self.workspaces.prefs.active.clone(), focus }
    }

    /// How the place on screen stands: the stream's scroll, the docs page.
    fn place_details(&self, cx: &App) -> Details {
        let tab = self.state.active_tab;
        let stream = (tab == NavigationTab::Timeline).then(|| self.feed.stream.scroll_top());
        let docs_page = (tab == NavigationTab::Docs).then(|| self.docs.page(cx)).flatten();
        Details { stream, docs_page }
    }

    /// Render hook: notes the place on screen (not under the Agent Forge or a welcome, which
    /// cover it), and puts the inspector where its thread was left.
    pub(in crate::ui::features::shell) fn sync_history(&mut self, cx: &App) {
        self.history.follow_network(&self.state.active_network_id);
        let arrival = self.history.arrival.take().unwrap_or(Arrival::Visit);
        if self.forge.is_none() && !self.workspaces.welcome {
            let (place, details) = (self.current_place(cx), self.place_details(cx));
            self.history.places.observe(place, details, arrival);
        }
        let thread = self.feed.selected_thread_post_id.as_ref().filter(|_| self.state.active_tab == NavigationTab::Timeline);
        self.history.threads.sync(thread, &self.inspector.scroll);
    }

    /// Back (or Forward): the place before (after) this one, as it was left.
    pub(in crate::ui::features::shell) fn step_history(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let visit = if forward { self.history.places.forward() } else { self.history.places.back() };
        if let Some(visit) = visit {
            self.restore_visit(visit, window, cx);
        }
    }

    /// Back, from a click ("← Results", the title bar's arrow).
    pub(in crate::ui::features::shell) fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.step_history(false, window, cx);
    }

    /// Forward, from a click.
    pub(in crate::ui::features::shell) fn go_forward(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.step_history(true, window, cx);
    }

    /// The mouse's back and forward side buttons, anywhere in the window (the docs use them
    /// first while they have pages to step through).
    pub(in crate::ui::features::shell) fn on_mouse_navigate(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.button {
            MouseButton::Navigate(NavigationDirection::Back) => self.go_back(window, cx),
            MouseButton::Navigate(NavigationDirection::Forward) => self.go_forward(window, cx),
            _ => {}
        }
    }
}
