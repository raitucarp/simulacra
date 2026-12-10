//! Choosing in the popover: moving the choice, inserting it and closing without a pick.

use super::ComposeAssist;
use crate::domain::compose::assist::completion;
use gpui_kit::*;

impl ComposeAssist {
    /// Moves the choice by `delta` rows (wrapping); `false` when the popover is closed.
    pub(super) fn step(&mut self, delta: isize, cx: &mut Context<Self>) -> bool {
        let Some(open) = self.open.as_mut() else { return false };
        let count = open.rows.len() as isize;
        open.selected = (open.selected as isize + delta).rem_euclid(count) as usize;
        cx.notify();
        true
    }

    /// Inserts the chosen row; `false` when the popover is closed.
    pub(super) fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(index) = self.open.as_ref().map(|open| open.selected) else { return false };
        self.pick(index, window, cx);
        true
    }

    /// Closes the popover until another token is typed; `false` when it was closed already.
    pub(super) fn dismiss(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(open) = self.open.take() else { return false };
        self.dismissed = Some(open.trigger.range.start);
        cx.notify();
        true
    }

    /// Puts row `index` in place of what is typed, followed by a space, and keeps typing there.
    pub(super) fn pick(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.open.take() else { return };
        let Some(row) = open.rows.get(index) else { return };
        self.pool = None;
        self.input.update(cx, |state, cx| {
            let (range, replacement) = completion(&state.value(), &open.trigger, &row.insert);
            state.set_selected_range(range, cx);
            state.replace(replacement, window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }
}
