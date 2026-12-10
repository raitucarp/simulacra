//! The popover's keys. The editor's own bindings (move up, new line, indent, escape) run
//! before any key listener, so the popover takes their actions in the capture phase, and only
//! while it is open: closed, every key does what it always does.

use super::ComposeAssist;
use gpui_kit::component::input::{Enter, Escape, IndentInline, MoveDown, MoveUp};
use gpui_kit::*;

/// `element` (an ancestor of the editor) with ↑/↓ choosing a row, Enter or Tab inserting it and
/// Esc closing the popover of `assist`.
pub fn assist_keys(element: Stateful<Div>, assist: &Entity<ComposeAssist>) -> Stateful<Div> {
    let (up, down, enter, tab, escape) = (assist.clone(), assist.clone(), assist.clone(), assist.clone(), assist.clone());
    element
        .capture_action(move |_: &MoveUp, _, cx| taken(up.update(cx, |this, cx| this.step(-1, cx)), cx))
        .capture_action(move |_: &MoveDown, _, cx| taken(down.update(cx, |this, cx| this.step(1, cx)), cx))
        .capture_action(move |action: &Enter, window, cx| {
            let plain = !action.secondary && !action.shift;
            taken(plain && enter.update(cx, |this, cx| this.accept(window, cx)), cx)
        })
        .capture_action(move |_: &IndentInline, window, cx| taken(tab.update(cx, |this, cx| this.accept(window, cx)), cx))
        .capture_action(move |_: &Escape, _, cx| taken(escape.update(cx, |this, cx| this.dismiss(cx)), cx))
}

/// Keeps a handled key from reaching the editor (and Esc from closing the dialog around it).
fn taken(handled: bool, cx: &mut App) {
    if handled {
        cx.stop_propagation();
    }
}
