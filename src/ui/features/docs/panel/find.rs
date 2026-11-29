//! The search box: results as the reader types, moved through with the arrow keys.

use super::super::actions::DocsAction;
use super::DocsPanel;
use crate::docs::search::shared;
use gpui_kit::*;

/// Most results listed.
const MAX_RESULTS: usize = 40;

impl DocsPanel {
    pub(super) fn set_query(&mut self, query: String, cx: &mut Context<Self>) {
        self.search.hits = if query.trim().is_empty() { Vec::new() } else { shared().search(&query, MAX_RESULTS) };
        self.search.query = query;
        self.search.selected = 0;
        cx.notify();
    }

    /// Empties the search box and goes back to the page.
    pub(super) fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.input.update(cx, |input, cx| input.set_value("", window, cx));
        self.set_query(String::new(), cx);
        self.focus_reader(window, cx);
    }

    pub(super) fn open_result(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(hit) = self.search.hits.get(at).cloned() else { return };
        self.clear_search(window, cx);
        self.open_from_click(&hit.slug, hit.anchor.as_deref(), window, cx);
    }

    /// Keys of the search box: up, down and Enter go to the results.
    pub(in crate::ui::features::docs) fn on_search_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() || !self.is_searching() {
            return;
        }
        let last = self.search.hits.len().saturating_sub(1);
        match event.keystroke.key.as_str() {
            "down" => self.search.selected = (self.search.selected + 1).min(last),
            "up" => self.search.selected = self.search.selected.saturating_sub(1),
            "enter" => self.act(DocsAction::Result(self.search.selected), window, cx),
            _ => return,
        }
        window.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    /// Escape closes the larger capture, then the drawer, then the search.
    pub(in crate::ui::features::docs) fn on_escape(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key != "escape" {
            return;
        }
        if self.zoom.take().is_some() || std::mem::take(&mut self.drawer) {
            cx.stop_propagation();
            cx.notify();
        } else if self.is_searching() {
            cx.stop_propagation();
            self.clear_search(window, cx);
        }
    }
}
