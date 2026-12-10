//! The docs screen in the shell (WS6): made the first time it opens, kept in step with the
//! theme and reading width, and opened by F1, the palette, Help and every "Learn more" link.

use super::view::AppView;
use crate::docs::LearnTopic;
use crate::state::NavigationTab;
use crate::ui::features::docs::{DocsPanel, OpenDocsPage};
use gpui_kit::*;

/// The screen, once it has been opened.
#[derive(Default)]
pub struct DocsHost {
    pub panel: Option<Entity<DocsPanel>>,
}

impl DocsHost {
    /// The open page, once the docs have been opened.
    pub fn page(&self, cx: &App) -> Option<String> {
        self.panel.as_ref()?.read(cx).current_page()
    }
}

impl AppView {
    /// The screen, made on its first opening.
    fn docs_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<DocsPanel> {
        if let Some(panel) = &self.docs.panel {
            return panel.clone();
        }
        let (theme, width) = (self.theme.clone(), self.state.preferences().appearance.reading_width);
        let panel = cx.new(|cx| DocsPanel::new(theme, width, window, cx));
        self.docs.panel = Some(panel.clone());
        panel
    }

    /// Opens the docs where they were left, or with the cursor in their search box.
    pub(crate) fn open_docs(&mut self, search: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.settings_first(move |view, window, cx| view.open_docs(search, window, cx), window, cx) {
            return;
        }
        self.select_nav(NavigationTab::Docs, window, cx);
        if search {
            self.docs_panel(window, cx).update(cx, |panel, cx| panel.focus_search(window, cx));
        }
    }

    /// Opens page `slug`, at `anchor` when it names a section.
    pub(crate) fn open_docs_at(&mut self, slug: &str, anchor: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        let (page, at) = (slug.to_string(), anchor.map(str::to_string));
        if self.settings_first(move |view, window, cx| view.open_docs_at(&page, at.as_deref(), window, cx), window, cx) {
            return;
        }
        self.docs_panel(window, cx).update(cx, |panel, cx| panel.open(slug, anchor, cx));
        self.select_nav(NavigationTab::Docs, window, cx);
    }

    /// Root listener of [`OpenDocsPage`].
    pub(in crate::ui::features::shell) fn on_open_docs_page(&mut self, action: &OpenDocsPage, window: &mut Window, cx: &mut Context<Self>) {
        let topic: LearnTopic = action.0;
        self.open_docs_at(topic.slug(), topic.anchor(), window, cx);
    }

    /// The docs show in the window, so Settings must not be over it: closes it first, asking
    /// about unsaved AI changes (U-03), and opens the docs with `then` once it has closed.
    /// Whether Settings was open (the docs then wait for `then`).
    fn settings_first(&mut self, then: impl Fn(&mut AppView, &mut Window, &mut Context<AppView>) + 'static, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.chrome.is_settings_open {
            return false;
        }
        self.close_settings_then(Some(std::rc::Rc::new(then)), window, cx);
        true
    }

    /// The docs became the open place: the reader gets the keyboard.
    pub(in crate::ui::features::shell) fn focus_docs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.docs_panel(window, cx).update(cx, |panel, cx| panel.focus_reader(window, cx));
    }

    /// Render hook: the theme and reading width in use.
    pub(super) fn sync_docs(&mut self, cx: &mut Context<Self>) {
        let Some(panel) = self.docs.panel.clone() else { return };
        let (theme, width) = (self.theme.clone(), self.state.preferences().appearance.reading_width);
        panel.update(cx, |panel, cx| panel.sync(&theme, width, cx));
    }

    /// The screen as the center column.
    pub(super) fn docs_page(&self) -> AnyElement {
        self.docs.panel.clone().map_or_else(|| div().into_any_element(), IntoElement::into_any_element)
    }
}
