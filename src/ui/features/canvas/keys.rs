//! Keys on the board: arrows nudge the selection (Shift: a grid step), Delete takes it off the
//! canvas, Escape lets go, Ctrl+A selects every card, Shift+1 fits the board, Shift+2 fits
//! the selection, Ctrl+V places a pasted post link, Ctrl+Z undoes and Ctrl+Shift+Z (or
//! Ctrl+Y) redoes (U-07).

use super::panel::CanvasPanel;
use crate::domain::canvas::geometry::GRID;
use crate::domain::canvas::paste::linked_post;
use crate::domain::canvas::CanvasItem;
use gpui_kit::*;

/// Board units of one plain nudge.
const NUDGE: i32 = 1;

/// The move of an arrow key.
fn arrow(key: &str, step: i32) -> Option<(i32, i32)> {
    Some(match key {
        "left" => (-step, 0),
        "right" => (step, 0),
        "up" => (0, -step),
        "down" => (0, step),
        _ => return None,
    })
}

impl CanvasPanel {
    pub(super) fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keys = &event.keystroke;
        let (key, shift, command) = (keys.key.as_str(), keys.modifiers.shift, keys.modifiers.control || (cfg!(target_os = "macos") && keys.modifiers.platform));
        let step = if shift { GRID } else { NUDGE };
        if let Some(by) = arrow(key, step).filter(|_| !self.selection.is_empty()) {
            let posts = self.selection.clone();
            self.edit_run("nudge", cx, |spec| spec.shift(&posts, by));
        } else if matches!(key, "delete" | "backspace") {
            self.remove_selected(window, cx);
        } else if command && (key == "y" || (shift && key == "z")) {
            self.redo(cx);
        } else if command && key == "z" {
            self.undo(cx);
        } else if key == "escape" {
            (self.selection, self.link, self.pending) = (Vec::new(), None, None);
        } else if command && key == "a" {
            self.selection = self.spec().map(|spec| spec.posts().cloned().collect()).unwrap_or_default();
        } else if command && key == "v" {
            self.paste(cx);
        } else if shift && key == "1" {
            self.zoom_to_fit(cx);
        } else if shift && key == "2" {
            self.zoom_to_selection(cx);
        } else {
            return;
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// Takes the selected connection, or else the selected cards, off the canvas.
    pub(super) fn remove_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.link.take() {
            self.edit(cx, |spec| {
                spec.remove_link(id);
            });
            return self.say_removed("canvas.undo.link_removed", 1, window, cx);
        }
        let posts = std::mem::take(&mut self.selection);
        if posts.is_empty() {
            return;
        }
        self.edit(cx, |spec| {
            for post in &posts {
                spec.remove(post);
            }
        });
        self.say_removed("canvas.undo.removed", posts.len(), window, cx);
    }

    /// Places the post a copied link names in the middle of the screen.
    fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(post) = cx.read_from_clipboard().and_then(|item| item.text()).and_then(|text| linked_post(&text)) else { return };
        let known = self.data.shelf.everything.iter().any(|row| row.post == post);
        if known {
            self.place_at(post, self.centre_point(), cx);
        }
    }

    /// Puts `post` with its top-left corner near `at` and selects it.
    pub(super) fn place_at(&mut self, post: crate::domain::PostId, (x, y): (i32, i32), cx: &mut Context<Self>) {
        let item = CanvasItem::at(&post, crate::domain::canvas::geometry::snap(x, GRID), crate::domain::canvas::geometry::snap(y, GRID));
        self.edit(cx, |spec| {
            spec.place(item);
        });
        self.selection = vec![post];
    }
}
