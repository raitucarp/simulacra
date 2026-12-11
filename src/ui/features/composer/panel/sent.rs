//! What a posted thread was in the composer (U-42): taken when it is submitted, so Undo can
//! remove the posts and put the thread back as it was written: its editors (or free text),
//! attachments, look, moment and feeling. A lock password is never kept; the lock row comes
//! back open and empty.
//!
//! The same snapshot is the draft kept in the vault (U-02): it is saved as JSON without its
//! mode (the place it is kept under says that) and without the lock row, which a kept draft
//! never has open.

use super::super::modal::ComposerModalMode;
use super::ComposerModalPanel;
use crate::domain::data::history::Attachments;
use crate::domain::media::{FileRef, ImageAttachment};
use crate::domain::post::{Intensity, Tint};
use crate::domain::symbols::PostSymbols;
use gpui_kit::*;
use serde::{Deserialize, Serialize};

/// The picked emojis, the intensity and the note of a feeling.
type Feeling = (Vec<String>, Intensity, String);

/// The composer as it stood when its thread was submitted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComposerDraft {
    #[serde(skip)]
    mode: ComposerModalMode,
    texts: Vec<String>,
    free: bool,
    link: Option<String>,
    images: Vec<ImageAttachment>,
    files: Vec<FileRef>,
    look: (Option<Tint>, PostSymbols),
    schedule: Option<String>,
    #[serde(skip)]
    locked: bool,
    feeling: Option<Feeling>,
}

impl ComposerDraft {
    /// Whether the thread itself (not a feeling posted beside it) holds anything.
    pub fn has_thread(&self) -> bool {
        self.texts.iter().any(|text| !text.trim().is_empty()) || self.link.is_some() || !self.images.is_empty() || !self.files.is_empty()
    }
}

impl ComposerModalPanel {
    /// Takes the composer as it stands now.
    pub(super) fn capture(&self, cx: &App) -> ComposerDraft {
        let texts = self.drafts.iter().map(|slot| slot.input.read(cx).value().to_string()).collect();
        let link = Some(self.link_input.read(cx).value().trim().to_string()).filter(|link| !link.is_empty());
        let schedule = self.schedule.open.then(|| self.schedule.input.read(cx).value().to_string());
        let feeling = self.feeling.open.then(|| (self.feeling.emojis.clone(), self.feeling.intensity, self.feeling.note.read(cx).value().to_string()));
        let look = (self.tint, self.symbols.chosen.clone());
        ComposerDraft { mode: self.mode.clone(), texts, free: self.free.on, link, images: self.image_attachments(cx), files: self.files.attached.clone(), look, schedule, locked: self.lock.open, feeling }
    }

    /// Puts `draft` back (Undo after posting): into a closed or untouched composer whole, or,
    /// for a feeling posted beside a kept draft, the feeling alone. `false` when the composer
    /// holds other work, which is never overwritten.
    pub fn restore(&mut self, draft: &ComposerDraft, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.is_open || !self.has_changes(cx) {
            self.open(draft.mode.clone(), window, cx);
            self.restore_thread(draft, window, cx);
        } else if draft.feeling.is_some() && !self.feeling.open && !self.schedule.open && !self.lock.open {
            self.restore_options(draft, window, cx);
        } else {
            return false;
        }
        cx.notify();
        true
    }

    pub(super) fn restore_thread(&mut self, draft: &ComposerDraft, window: &mut Window, cx: &mut Context<Self>) {
        self.free.on = draft.free;
        self.replace_draft(0, draft.texts.clone(), window, cx);
        self.prefill_attachments(Attachments::new(draft.link.clone(), draft.images.clone()).with_files(draft.files.clone()), window, cx);
        (self.tint, self.symbols.chosen) = draft.look.clone();
        self.restore_options(draft, window, cx);
        if draft.feeling.is_none() {
            self.focus_draft(self.drafts.len().saturating_sub(1), window, cx);
        }
    }

    /// The moment, the lock row and the feeling of `draft`.
    fn restore_options(&mut self, draft: &ComposerDraft, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(moment) = draft.schedule.clone() {
            self.schedule.open = true;
            self.schedule.input.update(cx, |state, cx| state.set_value(moment, window, cx));
        }
        self.lock.open = draft.locked;
        if let Some((emojis, intensity, note)) = draft.feeling.clone() {
            (self.feeling.open, self.feeling.emojis, self.feeling.intensity) = (true, emojis, intensity);
            self.feeling.note.update(cx, |state, cx| state.set_value(note, window, cx));
            self.feeling.note.update(cx, |state, cx| state.focus(window, cx));
        }
    }

    /// After a feeling went out: the draft beside it stays open to go on with, its moment and
    /// lock spent on the feeling.
    pub fn keep_draft_after_feeling(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reset_feeling(window, cx);
        self.reset_schedule(window, cx);
        self.reset_lock(window, cx);
        self.error = None;
        self.focus_open(window, cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::{ComposerDraft, ComposerModalMode};
    use crate::domain::post::{Intensity, Tint};

    #[test]
    fn a_kept_draft_carries_neither_its_mode_nor_the_lock() {
        let reply = crate::domain::Post::create("p1", "net", "user_main", "the parent").expect("post");
        let mode = ComposerModalMode::Reply(Box::new(crate::domain::AuthoredPost::new(reply, crate::domain::Profile::new_primary("user_main", "Sam", "@sam"))));
        let feeling = Some((vec!["🌱".to_string()], Intensity::new(3), "a note".to_string()));
        let look = (Some(Tint::Mint), Default::default());
        let draft = ComposerDraft { mode, texts: vec!["one".into(), "two".into()], free: false, link: Some("https://example.org".into()), images: Vec::new(), files: Vec::new(), look, schedule: Some("tomorrow 9:00".into()), locked: true, feeling };
        let json = serde_json::to_value(&draft).expect("json");
        assert!(json.get("mode").is_none() && json.get("locked").is_none(), "the place says the mode; a kept draft is never locked");
        let back: ComposerDraft = serde_json::from_value(json).expect("reads back");
        assert_eq!(back, ComposerDraft { mode: ComposerModalMode::NewThread, locked: false, ..draft });
    }
}
