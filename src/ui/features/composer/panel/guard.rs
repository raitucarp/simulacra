//! Guarded dismissal (U-01): Cancel, Esc and a click beside the window never throw work away
//! silently. A composer that changed since it opened asks before discarding, and a click on
//! the scrim leaves it open.

use super::ComposerModalPanel;
use crate::domain::post::Tint;
use crate::ui::feedback::{request_dismiss, request_dismiss_or_keep, DiscardPrompt, DismissFn, KeepChoice};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// What the composer holds, compared with what it held when it opened.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Snapshot {
    texts: Vec<String>,
    attachments: (String, String, Vec<String>, usize, usize), // the link, a typed image path, the images, the files, and what is still being attached
    feeling: (Vec<String>, String),
    tint: Option<Tint>,
}

/// The texts that hold something, trimmed: blank posts are not work to lose.
fn written(texts: Vec<String>) -> Vec<String> {
    texts.into_iter().map(|text| text.trim().to_string()).filter(|text| !text.is_empty()).collect()
}

impl ComposerModalPanel {
    fn snapshot(&self, cx: &App) -> Snapshot {
        let value = |input: &Entity<gpui_kit::component::input::InputState>| input.read(cx).value().trim().to_string();
        let texts = written(self.drafts.iter().map(|slot| slot.input.read(cx).value().to_string()).collect());
        let images = self.images.iter().map(|image| image.attachment.path.clone()).collect();
        let attachments = (value(&self.link_input), value(&self.image_input), images, self.files.attached.len(), self.pending_attachments());
        Snapshot { texts, attachments, feeling: (self.feeling.emojis.clone(), value(&self.feeling.note)), tint: self.tint }
    }

    /// Takes what the composer holds now as its starting point (on opening, after any prefill).
    pub(super) fn mark_pristine(&mut self, cx: &App) {
        self.pristine = self.snapshot(cx);
    }

    /// Whether closing now would lose something written, attached or picked since opening.
    pub(super) fn has_changes(&self, cx: &App) -> bool {
        self.snapshot(cx) != self.pristine
    }

    /// Images and files still being read in.
    pub(super) fn pending_attachments(&self) -> usize {
        self.pending_images + self.files.pending
    }

    /// Cancel and Esc: closes at once when nothing would be lost, otherwise asks first.
    pub fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.has_changes(cx) {
            return self.close(window, cx); // closed here: the panel is already being updated
        }
        let title = if self.is_editing() { t!("composer.discard.title_edit") } else { t!("composer.discard.title") }.to_string();
        let can_keep = self.can_keep_draft(); // U-02: "Save draft" keeps it for next time
        let description = if can_keep { t!("composer.discard.desc_save") } else { t!("composer.discard.desc") }.to_string();
        let prompt = DiscardPrompt { title, description, discard: t!("composer.discard.ok").to_string(), keep: t!("composer.discard.keep").to_string() };
        let (close, keep) = (self.closer(false, cx), self.closer(true, cx));
        match can_keep {
            true => request_dismiss_or_keep(prompt, KeepChoice { label: t!("composer.discard.save").to_string(), on_keep: keep }, close, window, cx),
            false => request_dismiss(true, prompt, close, window, cx),
        }
    }

    /// Closes the window from a dialog's answer, keeping its draft when `keep`.
    fn closer(&self, keep: bool, cx: &mut Context<Self>) -> DismissFn {
        let panel = cx.entity().downgrade();
        Rc::new(move |window, cx| {
            let _ = panel.update(cx, |panel, cx| panel.close_keeping(keep, window, cx));
        })
    }

    /// A click on the scrim closes an untouched composer and is ignored once there is work in it.
    pub(super) fn backdrop_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.has_changes(cx) {
            self.close(window, cx);
        }
    }

    /// New thread while the window is open: back to the post being written, nothing cleared.
    pub fn focus_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.feeling.open {
            self.feeling.search.update(cx, |state, cx| state.focus(window, cx));
        } else {
            self.focus_draft(self.active_draft.min(self.drafts.len().saturating_sub(1)), window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{written, Snapshot};

    fn texts(texts: &[&str]) -> Snapshot {
        Snapshot { texts: written(texts.iter().map(|text| text.to_string()).collect()), ..Snapshot::default() }
    }

    #[test]
    fn blank_posts_are_nothing_to_lose() {
        assert_eq!(texts(&["", "  \n "]), Snapshot::default());
        assert_ne!(texts(&["a thought"]), Snapshot::default());
    }

    #[test]
    fn an_edit_counts_only_once_the_text_changes() {
        let opened = texts(&["The post as published"]);
        assert_eq!(texts(&["The post as published  "]), opened);
        assert_ne!(texts(&["The post as published, and more"]), opened);
        assert_ne!(texts(&["The post as", "published"]), opened, "a split is a change");
    }

    #[test]
    fn an_attachment_or_a_tint_alone_is_a_change() {
        let image = Snapshot { attachments: (String::new(), String::new(), vec!["a.png".into()], 0, 0), ..Snapshot::default() };
        let pending = Snapshot { attachments: (String::new(), String::new(), Vec::new(), 0, 1), ..Snapshot::default() };
        assert_ne!(image, Snapshot::default());
        assert_ne!(pending, Snapshot::default());
        assert_ne!(Snapshot { tint: Some(crate::domain::post::Tint::Rose), ..Snapshot::default() }, Snapshot::default());
    }
}
