//! Offering the journal's kept draft back (U-02): Restore opens it in the editor (its entry
//! when that still exists, else as a new one), unless the editor holds unsaved text; Discard
//! forgets it, with Undo.

use super::draft::{JournalDraft, JournalDraftNote, JournalOffer};
use super::{EntryEditor, JournalPanel};
use crate::domain::journal::records::find;
use crate::domain::preferences::ToastKind;
use crate::ui::components::{RestoreAction, RestoreBar};
use crate::ui::dev_ids;
use crate::ui::features::journal::events::JournalEvent;
use crate::ui::feedback::show;
use gpui_kit::component::notification::Notification;
use gpui_kit::{Context, Window};
use rust_i18n::t;
use std::rc::Rc;

impl JournalPanel {
    /// Offers `draft`, kept at `saved_at`.
    pub fn offer_restore(&mut self, draft: JournalDraft, saved_at: jiff::Timestamp, cx: &mut Context<Self>) {
        self.offer = Some(JournalOffer { draft, saved_at });
        cx.notify();
    }

    fn restore_offered(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.unsaved_draft(cx).is_some() {
            show(ToastKind::Notice, Notification::warning(t!("drafts.restore_busy").to_string()), window, cx);
            return;
        }
        let Some(JournalOffer { draft, .. }) = self.offer.take() else { return };
        let id = draft.id.filter(|id| find(&self.data.book.entries, id).is_some());
        self.editor = Some(EntryEditor { id, prompt: draft.prompt, template: draft.template, preview: false });
        self.open_editor_with(draft.body, window, cx);
    }

    fn discard_offered(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let Some(JournalOffer { draft, saved_at }) = self.offer.take() else { return };
        cx.emit(JournalEvent::Draft(JournalDraftNote::Discarded(Box::new(draft), saved_at)));
        self.on_entry_change(cx); // what is open in the editor is saved from now on
        cx.notify();
    }

    /// The row offering the kept draft, while one waits.
    pub(in crate::ui::features::journal) fn restore_view(&self, cx: &mut Context<Self>) -> Option<RestoreBar> {
        let offer = self.offer.as_ref()?;
        let act = |action: fn(&mut Self, &mut Window, &mut Context<Self>)| -> RestoreAction {
            let panel = cx.entity().downgrade();
            Rc::new(move |window, cx| {
                let _ = panel.update(cx, |panel, cx| action(panel, window, cx));
            })
        };
        Some(RestoreBar {
            what: t!("drafts.kept.journal").to_string(),
            when: crate::ui::format::post_stamp(offer.saved_at),
            ids: (dev_ids::JOURNAL_RESTORE_BAR, dev_ids::JOURNAL_RESTORE, dev_ids::JOURNAL_RESTORE_DISCARD),
            on_restore: act(Self::restore_offered),
            on_discard: act(Self::discard_offered),
        })
    }
}
