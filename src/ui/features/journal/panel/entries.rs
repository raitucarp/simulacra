//! Writing entries: a new one (blank, on today's prompt or from a template), editing one,
//! saving, deleting, another prompt, the preview, and "Turn into a post".

use super::{EntryEditor, JournalPanel};
use crate::domain::journal::records::find;
use crate::domain::journal::templates::{template_body, Template};
use crate::domain::journal::{JournalEntry, RecordId};
use crate::ui::features::journal::events::JournalEvent;
use crate::ui::features::journal::tab::JournalTab;
use crate::ui::features::journal::text::tr;
use gpui_kit::{Context, Window};

impl JournalPanel {
    /// Opens the editor on a new entry for today (with today's prompt, or a template), asking
    /// first while the open entry holds unsaved text (U-04).
    pub fn new_entry(&mut self, template: Option<Template>, with_prompt: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.replace_editor(window, cx, move |this, window, cx| this.start_entry(template, with_prompt, window, cx));
    }

    fn start_entry(&mut self, template: Option<Template>, with_prompt: bool, window: &mut Window, cx: &mut Context<Self>) {
        let body = template.map(|t| template_body(&t.section_keys().iter().map(|k| tr(k)).collect::<Vec<_>>())).unwrap_or_default();
        let prompt = with_prompt.then(|| self.current_prompt());
        self.editor = Some(EntryEditor { id: None, prompt, template, preview: false });
        self.open_editor_with(body, window, cx);
    }

    /// Opens the entry `id` (from the palette).
    pub fn open_entry(&mut self, id: &RecordId, window: &mut Window, cx: &mut Context<Self>) {
        self.edit_entry(id, window, cx);
    }

    /// Opens the editor on the entry `id` (asking first, as [`Self::new_entry`]); the entry
    /// already open stays as it is.
    pub(in crate::ui::features::journal) fn edit_entry(&mut self, id: &RecordId, window: &mut Window, cx: &mut Context<Self>) {
        if self.editor.as_ref().and_then(|editor| editor.id.as_ref()) == Some(id) {
            self.tab = JournalTab::Journal;
            cx.notify();
            return self.fields.entry.update(cx, |state, cx| state.focus(window, cx));
        }
        let id = id.clone();
        self.replace_editor(window, cx, move |this, window, cx| this.load_entry(&id, window, cx));
    }

    fn load_entry(&mut self, id: &RecordId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(entry) = find(&self.data.book.entries, id).cloned() else { return };
        self.editor = Some(EntryEditor { id: Some(entry.id), prompt: entry.prompt, template: entry.template, preview: false });
        self.open_editor_with(entry.body, window, cx);
    }

    pub(super) fn open_editor_with(&mut self, body: String, window: &mut Window, cx: &mut Context<Self>) {
        self.tab = JournalTab::Journal;
        self.fields.entry.update(cx, |state, cx| {
            state.set_value(body, window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }

    /// Saves the open entry (a blank one is not kept); the editor stays on it.
    pub(in crate::ui::features::journal) fn save_entry(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.clone() else { return };
        let body = super::JournalFields::area_text(&self.fields.entry, cx);
        if body.trim().is_empty() {
            return;
        }
        let now = crate::time::now();
        let existing = editor.id.as_ref().and_then(|id| find(&self.data.book.entries, id)).cloned();
        let entry = match existing {
            Some(entry) => entry.edited(body, now),
            None => JournalEntry { prompt: editor.prompt, template: editor.template, ..JournalEntry::new(RecordId::random(), self.data.today, now, body) },
        };
        self.editor = Some(EntryEditor { id: Some(entry.id.clone()), ..editor });
        cx.emit(JournalEvent::SaveEntry(entry));
        self.forget_draft(cx); // U-02: the entry holds it now
        cx.notify();
    }

    pub(in crate::ui::features::journal) fn close_editor(&mut self, cx: &mut Context<Self>) {
        self.forget_draft(cx); // U-02: Close saved the entry first
        self.editor = None;
        cx.notify();
    }

    pub(in crate::ui::features::journal) fn delete_entry(&mut self, id: RecordId, cx: &mut Context<Self>) {
        if self.editor.as_ref().and_then(|e| e.id.as_ref()) == Some(&id) {
            self.forget_draft(cx); // U-02: deleted on purpose
            self.editor = None;
        }
        cx.emit(JournalEvent::DeleteEntry(id));
        cx.notify();
    }

    pub(in crate::ui::features::journal) fn another_prompt(&mut self, cx: &mut Context<Self>) {
        self.prompt = Some(self.current_prompt().next());
        cx.notify();
    }

    pub(in crate::ui::features::journal) fn toggle_preview(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = self.editor.as_mut() {
            editor.preview = !editor.preview;
            cx.notify();
        }
    }

    /// Opens the composer with the selected text of the editor (all of it without a selection).
    pub(in crate::ui::features::journal) fn turn_into_post(&mut self, cx: &mut Context<Self>) {
        let state = self.fields.entry.read(cx);
        let selected = state.selected_text().to_string();
        let text = if selected.trim().is_empty() { state.value().to_string() } else { selected };
        if !text.trim().is_empty() {
            cx.emit(JournalEvent::TurnIntoPost(text.trim().to_string()));
        }
    }

    /// "Turn into a post" on a saved entry in the list.
    pub(in crate::ui::features::journal) fn entry_into_post(&mut self, id: &RecordId, cx: &mut Context<Self>) {
        if let Some(entry) = find(&self.data.book.entries, id) {
            cx.emit(JournalEvent::TurnIntoPost(entry.body.trim().to_string()));
        }
    }
}
