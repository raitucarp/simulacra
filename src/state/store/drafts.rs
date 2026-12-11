//! Saved drafts (U-02) in the `settings` table: one JSON shelf, one draft per place. Never
//! carried by an export (the export's settings allow-list leaves it out).

use super::AppState;
use crate::domain::drafts::{DraftPlace, DraftShelf, SavedDraft};
use crate::storage::SettingKey;
use jiff::Timestamp;
use serde_json::Value;

impl AppState {
    /// Every saved draft (empty without a vault or when the row can't be read).
    pub fn saved_drafts(&self) -> DraftShelf {
        let raw = self.db.as_ref().and_then(|db| db.get_setting(SettingKey::SavedDrafts).ok().flatten());
        raw.map(|raw| DraftShelf::from_json(&raw)).unwrap_or_default()
    }

    /// The draft saved for `place`.
    pub fn saved_draft(&self, place: &DraftPlace) -> Option<SavedDraft> {
        self.saved_drafts().get(place).cloned()
    }

    /// Keeps `body` as the draft of `place`, saved `at`.
    pub fn save_draft(&self, place: DraftPlace, body: Value, at: Timestamp) {
        let mut shelf = self.saved_drafts();
        shelf.put(place, body, at);
        self.store_drafts(&shelf);
    }

    /// Forgets the draft of `place` (posted, or discarded on purpose).
    pub fn clear_draft(&self, place: &DraftPlace) {
        let mut shelf = self.saved_drafts();
        if shelf.remove(place) {
            self.store_drafts(&shelf);
        }
    }

    fn store_drafts(&self, shelf: &DraftShelf) {
        if let Some(ref db) = self.db {
            if let Err(e) = db.set_setting(SettingKey::SavedDrafts, &shelf.to_json()) {
                eprintln!("simulacra: failed to save a draft: {e}");
            }
        }
    }
}
