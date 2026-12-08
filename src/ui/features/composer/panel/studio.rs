//! The Text studio beside the editor: the host reads the edited text live (the stack
//! re-applies as the user types), "Apply" writes the shaped text back into the editor, and
//! the "…" menu's "Text studio" asks the host to open it.

use super::super::modal::ComposerModalMode;
use super::{ComposerModalEvent, ComposerModalPanel};
use crate::domain::PostId;
use gpui_kit::*;

impl ComposerModalPanel {
    /// The post being edited and its text as the editor holds it now.
    pub fn editing_text(&self, cx: &App) -> Option<(PostId, String)> {
        let ComposerModalMode::Edit(target) = &self.mode else { return None };
        let text = self.drafts.first().filter(|_| self.is_open)?.input.read(cx).value().to_string();
        Some((target.post.id.clone(), text))
    }

    /// Replaces the edited text (the studio's "Apply" while the editor is open).
    pub fn replace_editing_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(input) = self.drafts.first().map(|slot| slot.input.clone()) {
            input.update(cx, |state, cx| state.set_value(text.to_string(), window, cx));
        }
        cx.notify();
    }

    /// "Text studio" in the "…" menu.
    pub(super) fn open_text_studio(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if let ComposerModalMode::Edit(target) = &self.mode {
            cx.emit(ComposerModalEvent::TextStudio(target.post.id.clone()));
        }
    }
}
