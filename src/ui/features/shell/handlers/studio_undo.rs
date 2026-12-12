//! Taking a Text studio removal back (U-09): removing a modifier from the stack says so with
//! the shared Undo toast, and Undo puts the stack back as it was (and saves it again).

use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::domain::text_ops::ModifierStack;
use crate::domain::PostId;
use crate::ui::features::text_studio::StudioEvent;
use crate::ui::feedback::{undo_toast, UndoToast};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

impl AppView {
    /// Removes modifier `id` from the open stack, with Undo.
    pub(super) fn remove_studio_modifier(&mut self, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.studio.open.as_ref() else { return };
        let (post, before) = (session.post.clone(), session.studio.stack.clone());
        self.edit_studio(StudioEvent::Remove(id));
        let shell = cx.entity().downgrade();
        let on_undo = Rc::new(move |_: &mut Window, cx: &mut App| {
            let before = before.clone();
            let _ = shell.update(cx, |view, cx| view.put_studio_stack_back(&post, before, cx));
        });
        undo_toast(ToastKind::Confirmation, UndoToast { message: t!("studio.undo.removed").to_string(), text_size: self.theme.font_size_sm, on_undo, link: None }, window, cx);
        cx.notify();
    }

    /// Puts `stack` back on `post`'s studio, while it is still the one open.
    fn put_studio_stack_back(&mut self, post: &PostId, stack: ModifierStack, cx: &mut Context<Self>) {
        let Some(session) = self.studio.open.as_mut().filter(|session| &session.post == post) else { return };
        session.studio.stack = stack;
        self.save_studio();
        cx.notify();
    }
}
