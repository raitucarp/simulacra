//! The screen's keys: back, forward and find anywhere on it; scrolling and moving through the
//! links in the focused reader. (The tree reads its own keys.)

use super::super::links::step_link;
use super::super::tree_rows::{TreeKey, TreeMove};
use super::DocsPanel;
use crate::ui::features::docs::actions::DocsAction;
use crate::ui::keymap::is_mac;
use gpui_kit::*;

actions!(
    simulacra_docs,
    [GoBack, GoForward, FindInDocs, ScrollUp, ScrollDown, PageUp, PageDown, ScrollToTop, ScrollToBottom, NextLink, PreviousLink, FollowLink]
);

/// Key context of the whole screen.
pub const DOCS_KEY_CONTEXT: &str = "Docs";
/// Key context of the focused reading pane.
pub const READER_KEY_CONTEXT: &str = "DocsReader";
/// Lines an arrow key scrolls.
const ARROW_LINES: f32 = 3.0;
/// Share of the pane a page key scrolls.
const PAGE_SHARE: f32 = 0.9;

/// Registers the screen's bindings (once, at startup).
pub fn init_key_bindings(cx: &mut App) {
    cx.bind_keys(bindings());
    cx.bind_keys(match is_mac() {
        true => mac_bindings(),
        false => vec![KeyBinding::new("ctrl-f", FindInDocs, Some(DOCS_KEY_CONTEXT))],
    });
}

pub(in crate::ui::features::docs) fn mac_bindings() -> Vec<KeyBinding> {
    let screen = Some(DOCS_KEY_CONTEXT);
    vec![KeyBinding::new("cmd-f", FindInDocs, screen), KeyBinding::new("cmd-[", GoBack, screen), KeyBinding::new("cmd-]", GoForward, screen)]
}

/// The bindings of every system.
pub(in crate::ui::features::docs) fn bindings() -> Vec<KeyBinding> {
    let (screen, reader) = (Some(DOCS_KEY_CONTEXT), Some(READER_KEY_CONTEXT));
    vec![
        KeyBinding::new("alt-left", GoBack, screen),
        KeyBinding::new("alt-right", GoForward, screen),
        KeyBinding::new("up", ScrollUp, reader),
        KeyBinding::new("down", ScrollDown, reader),
        KeyBinding::new("pageup", PageUp, reader),
        KeyBinding::new("shift-space", PageUp, reader),
        KeyBinding::new("pagedown", PageDown, reader),
        KeyBinding::new("space", PageDown, reader),
        KeyBinding::new("home", ScrollToTop, reader),
        KeyBinding::new("end", ScrollToBottom, reader),
        KeyBinding::new("tab", NextLink, reader),
        KeyBinding::new("shift-tab", PreviousLink, reader),
        KeyBinding::new("enter", FollowLink, reader),
    ]
}

/// The tree key of `event`.
fn tree_key(event: &KeyDownEvent) -> Option<TreeKey> {
    match event.keystroke.key.as_str() {
        "up" => Some(TreeKey::Up),
        "down" => Some(TreeKey::Down),
        "left" => Some(TreeKey::Left),
        "right" => Some(TreeKey::Right),
        "home" => Some(TreeKey::First),
        "end" => Some(TreeKey::Last),
        _ => None,
    }
}

impl DocsPanel {
    /// Scrolls by `lines` lines of text.
    pub(in crate::ui::features::docs) fn scroll_lines(&mut self, down: bool, cx: &mut Context<Self>) {
        let line = self.theme.font_size_md * self.theme.line_height_reading;
        self.scroll_by(line * if down { ARROW_LINES } else { -ARROW_LINES }, cx);
    }

    /// Scrolls by most of what shows.
    pub(in crate::ui::features::docs) fn scroll_page(&mut self, down: bool, cx: &mut Context<Self>) {
        let Some(page) = &self.page else { return };
        let height = page.list.viewport_bounds().size.height * PAGE_SHARE;
        self.scroll_by(if down { height } else { -height }, cx);
    }

    fn scroll_by(&mut self, distance: Pixels, cx: &mut Context<Self>) {
        if let Some(page) = &self.page {
            page.list.scroll_by(distance);
            cx.notify();
        }
    }

    /// Scrolls to the top or the end of the page.
    pub(in crate::ui::features::docs) fn scroll_to_edge(&mut self, end: bool, cx: &mut Context<Self>) {
        let Some(page) = &self.page else { return };
        match end {
            true => page.list.scroll_to_end(),
            false => page.list.scroll_to(ListOffset::default()),
        }
        cx.notify();
    }

    /// Moves the link cursor; past either end the Tab key goes on to the next control.
    pub(in crate::ui::features::docs) fn step_link(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(page) = &self.page else { return };
        self.link_cursor = match (self.link_cursor, forward) {
            (None, true) => page.first_link_in_view(),
            (cursor, _) => step_link(&page.links(), cursor, forward),
        };
        match self.link_cursor.and_then(|number| page.row_of_link(number)) {
            Some(row) => page.list.scroll_to_reveal_item(row),
            None => cx.propagate(),
        }
        cx.notify();
    }

    /// Keys of the focused tree: arrows move and fold, Enter and Space open.
    pub(in crate::ui::features::docs) fn on_tree_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        if crate::ui::features::forge::widgets::is_activation(event) {
            cx.stop_propagation();
            let cursor = self.tree_cursor.clone();
            return self.choose_tree_row(&cursor, window, cx);
        }
        let Some(key) = tree_key(event) else { return };
        cx.stop_propagation();
        match super::super::tree_rows::tree_move(&self.tree_rows(), &self.tree_cursor, key) {
            TreeMove::To(row) => self.move_tree_cursor(row),
            TreeMove::Toggle(path) => self.act(DocsAction::Folder(path), window, cx),
            TreeMove::Stay => {}
        }
        cx.notify();
    }
}
