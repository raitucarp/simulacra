//! Taking back a change the vault failed to store (U-11). Every view changes at once and the
//! write follows on the vault worker; when it fails, the store and the views that keep their
//! own copy of vault data (review deck, learning records, journal, saved shelf) are read again,
//! so nothing shows that was not stored, and a toast that stays until closed says so.

use super::super::view::AppView;
use crate::error::AppError;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;

/// Notification id type of the rolled-back write; a newer failure replaces the last.
struct RolledBackNotice;

impl AppView {
    /// Rolls the views back to what the vault holds and tells why (`errors` came in one burst).
    pub(crate) fn roll_back_failed_writes(&mut self, errors: &[AppError], window: &mut Window, cx: &mut Context<Self>) {
        let Some(first) = errors.first() else { return };
        let reason = first.to_string();
        let message = match self.state.reload_from_vault() {
            Ok(()) => {
                self.reload_vault_copies(cx);
                t!("storage.rolled_back", error = reason)
            }
            Err(err) => t!("storage.write_failed", error = format!("{reason}; {err}")),
        };
        eprintln!("simulacra: {} write(s) failed: {reason}", errors.len());
        let note = Notification::error(message.to_string()).title(t!("storage.rolled_back_title").to_string()).id::<RolledBackNotice>();
        crate::ui::feedback::alert(note, window, cx);
        cx.notify();
    }

    /// Reads again what the views keep beside the store, and follows a theme that changed.
    pub(in crate::ui::features::shell) fn reload_vault_copies(&mut self, cx: &mut Context<Self>) {
        if self.theme != self.state.theme_tokens {
            self.theme = self.state.theme_tokens.clone();
            crate::theme::sync_kit_theme(&self.theme, cx);
        }
        let Some(vault) = self.state.db.clone() else { return };
        if let Ok(deck) = vault.load_review_deck() {
            self.review.deck = deck;
        }
        if let Ok(records) = vault.load_learning() {
            self.review.learning.records = records;
        }
        if let Ok(shelf) = vault.load_saved_shelf() {
            self.data.shelf = shelf;
        }
        if let Ok(book) = vault.load_journal_book() {
            self.journal.book = book;
            self.journal_changed(cx);
        }
        self.review_changed(cx);
    }
}
