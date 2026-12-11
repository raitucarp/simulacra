//! Saved drafts (U-02): what the writing window, the quick box and the journal editor hand
//! over is kept in the vault, one draft per place. A window opening where a draft was kept is
//! offered it back; a kept draft discarded on purpose can be brought back with Undo; and when
//! the app quits or its window closes, whatever is being written is kept at once.

use super::super::view::AppView;
use crate::domain::drafts::DraftPlace;
use crate::domain::preferences::ToastKind;
use crate::ui::features::composer::{ComposerDraft, DraftNote};
use crate::ui::features::journal::{JournalDraft, JournalDraftNote};
use crate::ui::feedback::{undo_toast, UndoToast};
use gpui_kit::*;
use rust_i18n::t;
use serde::Serialize;
use std::rc::Rc;

impl AppView {
    /// What the writing window says about its draft.
    pub(super) fn on_composer_draft(&mut self, note: &DraftNote, window: &mut Window, cx: &mut Context<Self>) {
        match note {
            DraftNote::Keep(place, draft) => self.keep_draft(place.clone(), draft.as_ref(), crate::time::now()),
            DraftNote::Forget(place) => self.state.clear_draft(place),
            DraftNote::Opened(place) => self.offer_composer_draft(place, cx),
            DraftNote::Discarded(place, draft, at) => {
                self.state.clear_draft(place);
                let (place, draft, at) = (place.clone(), draft.as_ref().clone(), *at);
                self.undo_discard(move |view, cx| {
                    view.keep_draft(place.clone(), &draft, at);
                    view.offer_composer_draft(&place, cx);
                }, window, cx);
            }
        }
    }

    /// What the journal editor says about its draft.
    pub(super) fn on_journal_draft(&mut self, note: &JournalDraftNote, window: &mut Window, cx: &mut Context<Self>) {
        match note {
            JournalDraftNote::Keep(draft) => self.keep_draft(DraftPlace::Journal, draft.as_ref(), crate::time::now()),
            JournalDraftNote::Forget => self.state.clear_draft(&DraftPlace::Journal),
            JournalDraftNote::Discarded(draft, at) => {
                self.state.clear_draft(&DraftPlace::Journal);
                let (draft, at) = (draft.as_ref().clone(), *at);
                self.undo_discard(move |view, cx| {
                    view.keep_draft(DraftPlace::Journal, &draft, at);
                    view.journal.panel.update(cx, |panel, cx| panel.offer_restore(draft.clone(), at, cx));
                }, window, cx);
            }
        }
    }

    /// The quick box's text as it stands (blank: nothing to keep).
    pub(crate) fn keep_quick_draft(&mut self, text: String) {
        match text.trim().is_empty() {
            true => self.state.clear_draft(&DraftPlace::Quick),
            false => self.keep_draft(DraftPlace::Quick, &text, crate::time::now()),
        }
    }

    fn keep_draft(&self, place: DraftPlace, body: &impl Serialize, at: jiff::Timestamp) {
        if let Ok(body) = serde_json::to_value(body) {
            self.state.save_draft(place, body, at);
        }
    }

    /// Offers the writing window the draft kept for `place`, if there is one.
    fn offer_composer_draft(&mut self, place: &DraftPlace, cx: &mut Context<Self>) {
        let Some(saved) = self.state.saved_draft(place) else { return };
        let Some(draft) = saved.body_as::<ComposerDraft>() else { return self.state.clear_draft(place) }; // written by a version that no longer reads
        self.composer_modal.update(cx, |panel, cx| {
            if panel.is_open() && &panel.draft_place() == place {
                panel.offer_restore(draft, saved.saved_at, cx);
            }
        });
    }

    /// "Draft discarded · Undo".
    fn undo_discard(&mut self, undo: impl Fn(&mut Self, &mut Context<Self>) + 'static, window: &mut Window, cx: &mut Context<Self>) {
        let shell = cx.entity().downgrade();
        let undo = Rc::new(undo);
        let on_undo = Rc::new(move |_: &mut Window, cx: &mut App| {
            let undo = undo.clone();
            let _ = shell.update(cx, |view, cx| undo(view, cx));
        });
        undo_toast(ToastKind::Confirmation, UndoToast { message: t!("drafts.discarded").to_string(), text_size: self.theme.font_size_sm, on_undo, link: None }, window, cx);
    }

    /// The journal's kept draft, offered when the page is built.
    pub(in crate::ui::features::shell) fn kept_journal_draft(state: &crate::state::AppState) -> Option<(JournalDraft, jiff::Timestamp)> {
        let saved = state.saved_draft(&DraftPlace::Journal)?;
        Some((saved.body_as::<JournalDraft>()?, saved.saved_at))
    }
}

impl AppView {
    /// Keeps what is being written when the app quits or its window closes.
    pub(in crate::ui::features::shell) fn keep_drafts_on_exit(cx: &mut Context<Self>) -> [Subscription; 2] {
        let on_quit = cx.on_app_quit(|view, cx| {
            view.keep_drafts_now(cx);
            async {}
        });
        [on_quit, cx.on_release(|view, cx| view.keep_drafts_now(cx))]
    }

    /// Hands over every draft as it stands, then waits until the vault has them.
    fn keep_drafts_now(&mut self, cx: &App) {
        match self.composer_modal.read(cx).draft_note(cx) {
            Some(DraftNote::Keep(place, draft)) => self.keep_draft(place, draft.as_ref(), crate::time::now()),
            Some(DraftNote::Forget(place)) => self.state.clear_draft(&place),
            _ => {}
        }
        match self.journal.panel.read(cx).draft_note(cx) {
            Some(JournalDraftNote::Keep(draft)) => self.keep_draft(DraftPlace::Journal, draft.as_ref(), crate::time::now()),
            Some(JournalDraftNote::Forget) => self.state.clear_draft(&DraftPlace::Journal),
            _ => {}
        }
        self.keep_quick_draft(self.feed.composer_view.read(cx).draft_text(cx));
        if let Some(db) = self.state.db.as_ref() {
            let _ = db.flush();
        }
    }
}
