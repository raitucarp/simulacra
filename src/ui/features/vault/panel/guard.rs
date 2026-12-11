//! Leaving the add / edit form (U-04): Back, Cancel and Esc leave a clean form at once and ask
//! "Discard your changes?" while it holds unsaved edits, and opening the form on another
//! document over unsaved edits asks the same way. Ctrl+S saves from anywhere in the form.

use super::VaultPanel;
use crate::ui::features::vault::screen::Screen;
use crate::ui::feedback::{request_dismiss, DiscardPrompt, DismissFn};
use gpui_kit::{actions, Context, Window};
use rust_i18n::t;
use std::rc::Rc;

actions!(simulacra_vault, [SaveDocument]);

/// Key context of the form, where Ctrl+S saves.
pub const VAULT_EDITOR_KEY_CONTEXT: &str = "VaultEditor";

impl VaultPanel {
    /// Back, Cancel and Esc: the previous screen, asking first when the form would lose edits.
    pub(in crate::ui::features::vault) fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.nav.current, Screen::Editor(_)) {
            return self.back(cx);
        }
        self.unless_unsaved(window, cx, |this, _, cx| {
            this.editor.mark_clean(cx);
            this.back(cx);
        });
    }

    /// Runs `then` at once while the form holds nothing unsaved, else once "Discard" is picked.
    pub(super) fn unless_unsaved(&mut self, window: &mut Window, cx: &mut Context<Self>, then: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static) {
        if !self.editor.is_dirty(cx) {
            return then(self, window, cx);
        }
        let panel = cx.entity().downgrade();
        let discard: DismissFn = Rc::new(move |window, cx| {
            let _ = panel.update(cx, |this, cx| then(this, window, cx));
        });
        let prompt = DiscardPrompt { description: t!("vault.discard_desc").to_string(), ..DiscardPrompt::default() };
        request_dismiss(true, prompt, discard, window, cx);
    }
}
