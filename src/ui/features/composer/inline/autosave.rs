//! The quick box's draft (U-02): typing starts the autosave clock, and the text as it then
//! stands goes to the shell, which keeps it in the vault. The quick box never closes, so the
//! next start simply puts the text back in it; posting empties it, which forgets the draft.

use super::PostComposerView;
use gpui_kit::*;

/// Keeps the quick box's text (blank: forget it).
pub type QuickDraftCallback = Box<dyn Fn(String, &mut App) + 'static>;

impl PostComposerView {
    /// Where the text goes when the autosave clock runs out.
    pub fn on_autosave(&mut self, keep: impl Fn(String, &mut App) + 'static) {
        self.autosave_to = Some(Box::new(keep));
    }

    /// Takes the autosave interval from Settings › Writing.
    pub fn set_autosave_seconds(&mut self, seconds: u32) {
        self.autosave.set_seconds(seconds);
    }

    /// The text as it stands (kept when the app quits).
    pub fn draft_text(&self, cx: &App) -> String {
        self.composer_input.read(cx).value().to_string()
    }

    /// The text changed: saves once the interval has passed.
    pub(super) fn on_draft_change(&mut self, cx: &mut Context<Self>) {
        if self.autosave_to.is_some() {
            self.autosave.touch(cx, Self::autosave_now);
        }
    }

    fn autosave_now(&mut self, cx: &mut Context<Self>) {
        self.autosave.saved();
        let text = self.draft_text(cx);
        if text == self.kept {
            return;
        }
        self.kept = text.clone();
        if let Some(keep) = self.autosave_to.as_ref() {
            keep(text, cx);
        }
    }
}
