//! Undo and Redo on the board (U-07): every change made here keeps the board as it stood
//! before (a run of nudges or of typing a label is one step), so Ctrl+Z, Ctrl+Shift+Z (or
//! Ctrl+Y) and the toolbar's buttons walk back and forth. Taking cards off says so with the
//! shared Undo toast, "3 cards taken off · Undo".

use super::events::CanvasEvent;
use super::panel::CanvasPanel;
use crate::domain::canvas::CanvasSpec;
use crate::domain::preferences::ToastKind;
use crate::domain::PostId;
use crate::ui::feedback::{undo_toast, UndoToast};
use gpui_kit::*;
use std::rc::Rc;

impl CanvasPanel {
    /// Changes the board, keeps the step for Undo, and asks the shell to keep the board.
    pub(super) fn edit(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut CanvasSpec)) {
        let Some(before) = self.spec().cloned() else { return };
        self.history.record(before);
        self.apply(cx, change);
    }

    /// As [`Self::edit`], one step with the changes of the same `run` just before it.
    pub(super) fn edit_run(&mut self, run: &'static str, cx: &mut Context<Self>, change: impl FnOnce(&mut CanvasSpec)) {
        let Some(before) = self.spec().cloned() else { return };
        self.history.record_run(run, before);
        self.apply(cx, change);
    }

    /// As [`Self::edit`] after a drag: the step keeps the cards where the drag found them.
    pub(super) fn edit_dragged(&mut self, start: &[(PostId, (i32, i32))], cx: &mut Context<Self>, change: impl FnOnce(&mut CanvasSpec)) {
        let Some(mut before) = self.spec().cloned() else { return };
        for (post, at) in start {
            if let Some(item) = before.item_mut(post) {
                (item.x, item.y) = *at;
            }
        }
        self.history.record(before);
        self.apply(cx, change);
    }

    fn apply(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut CanvasSpec)) {
        let Some(canvas) = self.data.canvas.as_mut() else { return };
        change(&mut canvas.spec);
        cx.emit(CanvasEvent::Save(canvas.id.clone(), canvas.spec.clone()));
        cx.notify();
    }

    /// Puts the board back as it was before the last change.
    pub(super) fn undo(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.spec().cloned() else { return };
        if let Some(back) = self.history.undo(current) {
            self.put_board(back, cx);
        }
    }

    /// Makes the change Undo took back again.
    pub(super) fn redo(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.spec().cloned() else { return };
        if let Some(forward) = self.history.redo(current) {
            self.put_board(forward, cx);
        }
    }

    /// Undoes every step taken since Undo could take `depth` steps.
    fn undo_back_to(&mut self, depth: usize, cx: &mut Context<Self>) {
        while self.history.depth() >= depth && self.history.can_undo() {
            self.undo(cx);
        }
    }

    fn put_board(&mut self, spec: CanvasSpec, cx: &mut Context<Self>) {
        let Some(canvas) = self.data.canvas.as_mut() else { return };
        canvas.spec = spec;
        cx.emit(CanvasEvent::Save(canvas.id.clone(), canvas.spec.clone()));
        let spec = &canvas.spec;
        self.selection.retain(|post| spec.holds(post));
        self.link = self.link.filter(|id| spec.link(*id).is_some());
        cx.notify();
    }

    /// Before the shell hands over `data`: another canvas starts with no steps; a change made
    /// outside the board (a sticky written, replies brought in) becomes a step of its own.
    pub(super) fn keep_outside_change(&mut self, switched: bool, data: &super::events::CanvasData) {
        let (Some(old), Some(new)) = (self.spec(), data.canvas.as_ref().map(|canvas| &canvas.spec)) else { return self.history.clear() };
        if switched {
            self.history.clear();
        } else if &old.clone().tidied() != new && self.gesture.is_none() {
            self.history.record(old.clone());
        }
    }

    /// "3 cards taken off · Undo" (the plural message `key`), once `count` things left the board.
    pub(super) fn say_removed(&self, key: &str, count: usize, window: &mut Window, cx: &mut Context<Self>) {
        let (panel, depth) = (cx.entity().downgrade(), self.history.depth());
        let on_undo = Rc::new(move |_: &mut Window, cx: &mut App| {
            let _ = panel.update(cx, |this, cx| this.undo_back_to(depth, cx));
        });
        let message = crate::i18n::t_count(key, count);
        undo_toast(ToastKind::Confirmation, UndoToast { message, text_size: self.theme.font_size_sm, on_undo, link: None }, window, cx);
    }
}
