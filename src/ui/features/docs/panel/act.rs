//! Carrying out what the screen is asked to do.

use super::super::actions::DocsAction;
use super::{DocsPanel, OpenPage};
use crate::docs::link::resolve;
use crate::docs::{library, LinkTarget};
use gpui_kit::*;

/// Where a page opens.
enum Start {
    Top,
    Section(String),
    /// Where it was read to.
    Resume,
}

impl DocsPanel {
    /// Opens page `slug` at its top, or at `anchor`.
    pub fn open(&mut self, slug: &str, anchor: Option<&str>, cx: &mut Context<Self>) {
        let start = anchor.map_or(Start::Top, |anchor| Start::Section(anchor.to_string()));
        self.show(slug, start, cx);
        self.history.visit(slug);
    }

    /// Shows `slug`, remembering where the page before it was read to.
    fn show(&mut self, slug: &str, start: Start, cx: &mut Context<Self>) {
        self.remember_place();
        let same = self.page.as_ref().is_some_and(|page| page.page.slug == slug);
        if !same {
            let Some(page) = OpenPage::load(slug) else { return };
            self.page = Some(page);
            self.images = RetainAllImageCache::new(cx);
            self.contents_open = false;
        }
        self.show_in_tree(slug);
        (self.link_cursor, self.zoom, self.drawer) = (None, None, false);
        if let Some(page) = &mut self.page {
            match (start, self.history.place(slug)) {
                (Start::Section(anchor), _) => page.scroll_to_section(&anchor),
                (Start::Resume, Some(place)) => page.scroll_to(place),
                _ => page.list.scroll_to(ListOffset::default()),
            }
        }
        cx.notify();
    }

    /// Opens page `slug` where it was read to (P17: the docs as a place Back returns to).
    pub fn resume(&mut self, slug: &str, cx: &mut Context<Self>) {
        self.show(slug, Start::Resume, cx);
        self.history.visit(slug);
    }

    /// Keeps where the open page is read to.
    pub fn remember_place(&mut self) {
        if let Some(page) = &self.page {
            self.history.remember(&page.page.slug, page.place());
        }
    }

    /// Carries out `action`.
    pub(in crate::ui::features::docs) fn act(&mut self, action: DocsAction, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            DocsAction::FollowLink(number) => {
                let href = self.page.as_ref().and_then(|page| page.page.links.get(number).cloned());
                self.follow(href, window, cx);
            }
            DocsAction::FollowHref(href) => self.follow(Some(href), window, cx),
            DocsAction::Open { slug, anchor } => self.open_from_click(&slug, anchor.as_deref(), window, cx),
            DocsAction::Resume(slug) => self.resume(&slug, cx),
            DocsAction::Section(anchor) => self.scroll_to_section(&anchor),
            DocsAction::Tab(id, at) => self.choose(|choices| _ = choices.tabs.insert(id, at)),
            DocsAction::Accordion(id) => self.choose(|choices| if !choices.open.remove(&id) { choices.open.insert(id); }),
            DocsAction::Folder(path) => self.toggle_folder(path),
            DocsAction::Zoom { id, alt } => self.zoom = Some((id, alt)),
            DocsAction::CloseZoom => self.zoom = None,
            DocsAction::Back => self.step_history(false, cx),
            DocsAction::Forward => self.step_history(true, cx),
            DocsAction::Drawer => self.drawer = !self.drawer,
            DocsAction::Contents => self.contents_open = !self.contents_open,
            DocsAction::Result(at) => self.open_result(at, window, cx),
        }
        cx.notify();
    }

    fn choose(&mut self, change: impl FnOnce(&mut super::super::rows::Choices)) {
        if let Some(page) = &mut self.page {
            page.choose(change);
        }
    }

    fn scroll_to_section(&mut self, anchor: &str) {
        if let Some(page) = &mut self.page {
            page.scroll_to_section(anchor);
        }
    }

    /// Follows a link: a page opens here, an address in the system browser.
    fn follow(&mut self, href: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(href) = href else { return };
        let from = self.history.current().unwrap_or_default().to_string();
        match resolve(library(), &from, &href) {
            LinkTarget::Page { slug, anchor } => self.open_from_click(&slug, anchor.as_deref(), window, cx),
            LinkTarget::External(url) => cx.open_url(&url),
            LinkTarget::Missing(_) => {}
        }
    }

    /// Opens a page the reader chose; the keyboard goes to the text.
    pub(super) fn open_from_click(&mut self, slug: &str, anchor: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        self.open(slug, anchor, cx);
        self.focus_reader(window, cx);
    }

    /// Alt+← / Alt+→ and the mouse's side buttons: a step through the pages visited; whether
    /// there was one that way (without, the window's own Back and Forward take the key, P17).
    pub(in crate::ui::features::docs) fn step_pages(&mut self, forward: bool, cx: &mut Context<Self>) -> bool {
        let can = if forward { self.history.can_go_forward() } else { self.history.can_go_back() };
        if can {
            self.step_history(forward, cx);
            cx.notify();
        }
        can
    }

    fn step_history(&mut self, forward: bool, cx: &mut Context<Self>) {
        let slug = if forward { self.history.forward() } else { self.history.back() };
        if let Some(slug) = slug {
            self.show(&slug, Start::Resume, cx);
        }
    }
}
