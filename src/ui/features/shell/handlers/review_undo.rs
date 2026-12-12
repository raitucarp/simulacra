//! Taking review changes back (U-09): "Undo last answer" puts the item's schedule back and
//! drops the logged answer; items of a post put back from the Trash come back from retirement.

use super::super::view::AppView;
use crate::domain::review::{Anchor, ItemId, ReviewItem};
use gpui_kit::*;

impl AppView {
    /// Takes the last answer back when it was given to item `id`.
    pub(in crate::ui::features::shell) fn undo_review_answer(&mut self, id: &ItemId, cx: &mut Context<Self>) {
        let Some((before, entry)) = self.review.last_answer.take().filter(|(item, _)| &item.id == id) else { return };
        if let Some(db) = &self.state.db {
            let _ = db.drop_review_entry(entry.clone());
        }
        self.review.deck = std::mem::take(&mut self.review.deck).without_entry(&entry);
        self.store_review_items(vec![before], cx);
    }

    /// Brings back the items anchored to post `post`, retired when it went to the Trash.
    pub(in crate::ui::features::shell) fn unretire_items_of(&mut self, post: &str, cx: &mut Context<Self>) {
        let anchored = |item: &ReviewItem| matches!(item.subject.anchor(), Some(Anchor::Post { id }) if id == post);
        let back: Vec<ReviewItem> = self.review.deck.items.iter().filter(|item| item.retired && anchored(item)).map(|item| ReviewItem { retired: false, ..item.clone() }).collect();
        if !back.is_empty() {
            self.store_review_items(back, cx);
        }
    }
}
