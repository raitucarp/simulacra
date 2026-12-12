//! Taking a removal back (U-09): removing a post from the thread or an attached image says so
//! with the shared Undo toast, and Undo puts it back where it was, while the same composition
//! is still open.

use super::{ComposerImage, ComposerModalPanel, DraftSlot};
use crate::domain::preferences::ToastKind;
use crate::ui::feedback::{undo_toast, UndoToast};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// What was removed, and where it stood.
pub(super) enum Taken {
    Post(usize, DraftSlot),
    Image(usize, ComposerImage),
}

/// Removals that can still be taken back: `(key, composition, what)`.
#[derive(Default)]
pub(super) struct Removed {
    next: u64,
    kept: Vec<(u64, u64, Taken)>,
}

impl ComposerModalPanel {
    /// Keeps `taken` and offers Undo for it.
    pub(super) fn offer_put_back(&mut self, taken: Taken, window: &mut Window, cx: &mut Context<Self>) {
        let message = match taken {
            Taken::Post(..) => t!("composer.undo.post_removed").to_string(),
            Taken::Image(..) => t!("composer.undo.image_removed").to_string(),
        };
        let (session, key) = (self.session, self.removed.next);
        self.removed.next += 1;
        self.removed.kept.retain(|(_, kept, _)| *kept == session);
        self.removed.kept.push((key, session, taken));
        let panel = cx.entity().downgrade();
        let on_undo = Rc::new(move |window: &mut Window, cx: &mut App| {
            let _ = panel.update(cx, |this, cx| this.put_back(key, window, cx));
        });
        undo_toast(ToastKind::Confirmation, UndoToast { message, text_size: self.theme.font_size_sm, on_undo, link: None }, window, cx);
    }

    /// Puts removal `key` back, unless its composition has closed since.
    fn put_back(&mut self, key: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(at) = self.removed.kept.iter().position(|(kept, _, _)| *kept == key) else { return };
        let (_, session, taken) = self.removed.kept.remove(at);
        if session != self.session || !self.is_open {
            return;
        }
        match taken {
            Taken::Post(index, slot) => {
                let index = index.min(self.drafts.len());
                self.drafts.insert(index, slot);
                self.focus_draft(index, window, cx);
            }
            Taken::Image(index, image) => self.images.insert(index.min(self.images.len()), image),
        }
        cx.notify();
    }
}
