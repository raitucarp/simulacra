//! Offering a kept draft back (U-02): opened in a place with a kept draft, the window shows
//! "Unsent reply · 10:42 · Restore · Discard" above the editor. Restore puts the thread back
//! into an untouched window (never over new writing); Discard forgets it, with Undo. Until
//! one is picked, the kept draft is not saved over.

use super::super::modal::ComposerModalMode;
use super::autosave::DraftNote;
use super::{ComposerDraft, ComposerModalEvent, ComposerModalPanel};
use crate::domain::preferences::ToastKind;
use crate::ui::components::{RestoreAction, RestoreBar};
use crate::ui::dev_ids;
use crate::ui::feedback::show;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// A kept draft waiting for Restore or Discard.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct RestoreOffer {
    pub draft: ComposerDraft,
    pub saved_at: jiff::Timestamp,
}

impl ComposerModalPanel {
    /// Offers `draft`, kept at `saved_at` for the open window's place.
    pub fn offer_restore(&mut self, draft: ComposerDraft, saved_at: jiff::Timestamp, cx: &mut Context<Self>) {
        if self.is_open && !self.lock.open {
            self.offer = Some(RestoreOffer { draft, saved_at });
            cx.notify();
        }
    }

    /// Restore: the kept thread into the window, unless something new was written there.
    fn restore_offered(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.has_changes(cx) {
            show(ToastKind::Notice, Notification::warning(t!("drafts.restore_busy").to_string()), window, cx);
            return;
        }
        let Some(offer) = self.offer.take() else { return };
        self.restore_thread(&offer.draft, window, cx);
        cx.notify();
    }

    /// Discard: forgets the kept draft (the shell offers Undo).
    fn discard_offered(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let Some(offer) = self.offer.take() else { return };
        cx.emit(ComposerModalEvent::Draft(DraftNote::Discarded(self.draft_place(), Box::new(offer.draft), offer.saved_at)));
        self.on_change(cx); // what was written beside the offer is saved from now on
        cx.notify();
    }

    /// The row offering the kept draft, while one waits.
    pub(super) fn restore_view(&self, cx: &mut Context<Self>) -> Option<RestoreBar> {
        let offer = self.offer.as_ref()?;
        let act = |action: fn(&mut Self, &mut Window, &mut Context<Self>)| -> RestoreAction {
            let panel = cx.entity().downgrade();
            Rc::new(move |window, cx| {
                let _ = panel.update(cx, |panel, cx| action(panel, window, cx));
            })
        };
        Some(RestoreBar {
            what: what_was_kept(&self.mode),
            when: crate::ui::format::post_stamp(offer.saved_at),
            ids: (dev_ids::COMPOSER_RESTORE_BAR, dev_ids::COMPOSER_RESTORE, dev_ids::COMPOSER_RESTORE_DISCARD),
            on_restore: act(Self::restore_offered),
            on_discard: act(Self::discard_offered),
        })
    }
}

/// "Unsent thread", "Unsent reply", "Unsent quote" or "Unsaved edit".
fn what_was_kept(mode: &ComposerModalMode) -> String {
    match mode {
        ComposerModalMode::NewThread => t!("drafts.kept.thread"),
        ComposerModalMode::Reply(_) => t!("drafts.kept.reply"),
        ComposerModalMode::Quote(_) => t!("drafts.kept.quote"),
        ComposerModalMode::Edit(_) => t!("drafts.kept.edit"),
    }
    .to_string()
}
