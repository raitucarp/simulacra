//! The journal editor's kept draft (U-02): while an entry is open, typing starts the autosave
//! clock and the text the entry does not hold yet is kept in the vault, so a crash or a quit
//! never loses it. Saving the entry, closing the editor (which saves) or deleting the entry
//! forgets it. On the next start a kept draft is offered back above the page: "Unsaved
//! journal entry · Restore · Discard"; until one is picked, nothing new is saved over it.

use super::{EntryEditor, JournalPanel};
use crate::domain::journal::prompts::Prompt;
use crate::domain::journal::records::find;
use crate::domain::journal::templates::Template;
use crate::domain::journal::RecordId;
use crate::ui::features::journal::events::JournalEvent;
use gpui_kit::{App, Context};
use serde::{Deserialize, Serialize};

/// The open entry as it stands: which entry (none: a new one), its prompt and template, and
/// the text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalDraft {
    pub id: Option<RecordId>,
    pub prompt: Option<Prompt>,
    pub template: Option<Template>,
    pub body: String,
}

/// What the shell does with the journal's draft.
#[derive(Debug, Clone, PartialEq)]
pub enum JournalDraftNote {
    Keep(Box<JournalDraft>),
    /// Nothing unsaved: the entry holds what the editor holds, or the editor is blank.
    Forget,
    /// The offered draft was discarded on purpose (the shell offers Undo).
    Discarded(Box<JournalDraft>, jiff::Timestamp),
}

/// A kept draft waiting for Restore or Discard.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::ui::features::journal) struct JournalOffer {
    pub draft: JournalDraft,
    pub saved_at: jiff::Timestamp,
}

impl JournalPanel {
    /// Takes the autosave interval from Settings › Writing.
    pub fn set_autosave_seconds(&mut self, seconds: u32) {
        self.autosave.set_seconds(seconds);
    }

    /// What to keep right now; `None` with no entry open or while a kept draft waits.
    pub fn draft_note(&self, cx: &App) -> Option<JournalDraftNote> {
        if self.editor.is_none() || self.offer.is_some() {
            return None;
        }
        Some(self.unsaved_draft(cx).map_or(JournalDraftNote::Forget, |draft| JournalDraftNote::Keep(Box::new(draft))))
    }

    /// The open entry, when its text is neither blank nor what the entry already holds.
    pub(super) fn unsaved_draft(&self, cx: &App) -> Option<JournalDraft> {
        let EntryEditor { id, prompt, template, .. } = self.editor.clone()?;
        let body = super::JournalFields::area_text(&self.fields.entry, cx);
        let stored = id.as_ref().and_then(|id| find(&self.data.book.entries, id)).map(|entry| entry.body.as_str());
        (!body.trim().is_empty() && stored != Some(body.as_str())).then(|| JournalDraft { id, prompt, template, body })
    }

    /// The entry's text changed: saves once the interval has passed.
    pub(super) fn on_entry_change(&mut self, cx: &mut Context<Self>) {
        if self.editor.is_some() {
            self.autosave.touch(cx, Self::autosave_now);
        }
    }

    fn autosave_now(&mut self, cx: &mut Context<Self>) {
        self.autosave.saved();
        if let Some(note) = self.draft_note(cx) {
            self.hand_over(note, cx);
        }
    }

    /// Emits `note` unless it is what was handed over last.
    pub(super) fn hand_over(&mut self, note: JournalDraftNote, cx: &mut Context<Self>) {
        if self.last_note.as_ref() != Some(&note) {
            self.last_note = Some(note.clone());
            cx.emit(JournalEvent::Draft(note));
        }
    }

    /// The entry was saved, closed or deleted: nothing of it is left to keep.
    pub(super) fn forget_draft(&mut self, cx: &mut Context<Self>) {
        self.autosave.saved();
        if self.offer.is_none() {
            self.hand_over(JournalDraftNote::Forget, cx);
        }
    }
}
