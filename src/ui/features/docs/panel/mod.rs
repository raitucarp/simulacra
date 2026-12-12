//! The docs screen's view: the open page, the tree, the search and the visits. It lives as long
//! as the window, so every page keeps its reading position for the session.

mod act;
mod find;
mod keys;
mod open_page;
mod tree;

pub(super) use keys::DOCS_KEY_CONTEXT;
pub use keys::init_key_bindings;
#[cfg(test)]
pub(super) use keys::{bindings, mac_bindings};
pub(super) use keys::{FindInDocs, FollowLink, GoBack, GoForward, NextLink, PageDown, PageUp, PreviousLink, READER_KEY_CONTEXT, ScrollDown, ScrollToBottom, ScrollToTop, ScrollUp};
pub(super) use open_page::OpenPage;

use super::history::History;
use crate::docs::search::DocsHit;
use crate::domain::preferences::ReadingWidth;
use crate::theme::ThemeTokens;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use rust_i18n::t;
use std::collections::HashSet;

/// The docs screen.
pub struct DocsPanel {
    pub(super) theme: ThemeTokens,
    pub(super) reading_width: ReadingWidth,
    pub(super) history: History,
    pub(super) page: Option<OpenPage>,
    /// Folders of the tree that are unfolded.
    pub(super) open_folders: HashSet<String>,
    /// Those unfolded only because the open page is inside them.
    pub(super) auto_folders: HashSet<String>,
    /// The tree row the arrow keys move from.
    pub(super) tree_cursor: String,
    /// The tree drawer is open (where the tree is not a pane).
    pub(super) drawer: bool, pub(super) drawer_return: crate::ui::components::FocusReturn, // U-27: the drawer gives the keyboard back
    /// The contents under the title are unfolded.
    pub(super) contents_open: bool,
    pub(super) search: DocsSearch,
    pub(super) tree_focus: FocusHandle,
    /// The tree had the keyboard when the screen was last drawn.
    pub(super) tree_has_focus: bool,
    pub(super) reader_focus: FocusHandle,
    /// The link the Tab key stopped on.
    pub(super) link_cursor: Option<usize>,
    /// The capture shown larger, and what it shows.
    pub(super) zoom: Option<(String, String)>,
    /// The captures of the open page, let go of with it.
    pub(super) images: Entity<RetainAllImageCache>,
    pub(super) tree_scroll: ScrollHandle,
    _subscription: Subscription,
}

/// The search box and what it found.
pub(super) struct DocsSearch {
    pub input: Entity<InputState>,
    pub query: String,
    pub hits: Vec<DocsHit>,
    pub selected: usize,
}

impl DocsPanel {
    pub fn new(theme: ThemeTokens, reading_width: ReadingWidth, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = t!("docs.search.placeholder").to_string();
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let subscription = cx.subscribe_in(&input, window, |this: &mut Self, input, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                let query = input.read(cx).value().to_string();
                this.set_query(query, cx);
            }
        });
        // The first search should not wait for the index.
        cx.background_executor().spawn(async { _ = crate::docs::search::shared() }).detach();
        let mut panel = Self {
            theme,
            reading_width,
            history: History::default(),
            page: None,
            open_folders: HashSet::new(),
            auto_folders: HashSet::new(),
            tree_cursor: String::new(),
            drawer: false, drawer_return: Default::default(),
            contents_open: false,
            search: DocsSearch { input, query: String::new(), hits: Vec::new(), selected: 0 },
            tree_focus: cx.focus_handle(),
            tree_has_focus: false,
            reader_focus: cx.focus_handle(),
            link_cursor: None,
            zoom: None,
            images: RetainAllImageCache::new(cx),
            tree_scroll: ScrollHandle::new(),
            _subscription: subscription,
        };
        panel.open("", None, cx);
        panel
    }

    /// Adopts the theme and reading width in use.
    pub fn sync(&mut self, theme: &ThemeTokens, reading_width: ReadingWidth, cx: &mut Context<Self>) {
        if &self.theme == theme && self.reading_width == reading_width {
            return;
        }
        self.theme = theme.clone();
        self.reading_width = reading_width;
        if let Some(page) = &self.page {
            page.list.remeasure();
        }
        cx.notify();
    }

    /// The slug of the open page.
    pub fn current_page(&self) -> Option<String> {
        self.history.current().map(str::to_string)
    }

    /// Gives the reader the keyboard.
    pub fn focus_reader(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.reader_focus, cx);
    }

    /// Gives the search box the keyboard.
    pub fn focus_search(&self, window: &mut Window, cx: &mut App) {
        self.search.input.update(cx, |input, cx| input.focus(window, cx));
    }

    /// The line length the reading-width preference asks for.
    pub(super) fn measure(&self) -> Pixels {
        match self.reading_width {
            ReadingWidth::Narrow => self.theme.reader_measure_narrow_width,
            ReadingWidth::Comfortable => self.theme.reader_measure_width,
            ReadingWidth::Wide => self.theme.reader_measure_wide_width,
        }
    }

    /// Whether the search results are showing in place of the page.
    pub(super) fn is_searching(&self) -> bool {
        !self.search.query.trim().is_empty()
    }
}
