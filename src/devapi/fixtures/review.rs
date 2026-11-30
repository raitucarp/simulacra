//! The demo's review deck: items anchored to posts and passages, and the answers given since,
//! replayed through the scheduler so every due date is the one it would really have.

use crate::domain::journal::journal_day;
use crate::domain::review::item::{Anchor, AnchorSide, ItemId, ReviewItem, Subject};
use crate::domain::review::log::{apply_answer, Answer, ReviewMode};
use crate::domain::review::schedule::{ItemSchedule, Policy};
use crate::domain::review::Grade;
use crate::domain::NetworkId;
use crate::error::Result;
use crate::storage::Vault;
use jiff::civil::Date;
use jiff::Timestamp;
use serde::Deserialize;

const NETWORK: &str = "net_philosophy";
/// Desired retention the answers were scheduled with, in percent.
const RETENTION: u32 = 90;

/// One item as the fixture writes it: on a post, or on a passage (`text`) of a document.
#[derive(Deserialize)]
pub(super) struct ItemRow {
    id: String,
    #[serde(default)]
    post: Option<String>,
    #[serde(default)]
    document: Option<String>,
    #[serde(default)]
    text: String,
    side: AnchorSide,
    written: String,
    tags: Vec<String>,
    at: Timestamp,
    answers: Vec<(Timestamp, Grade)>,
}

fn day(at: Timestamp) -> Date {
    journal_day(&crate::time::local(at))
}

impl ItemRow {
    fn anchor(&self) -> Anchor {
        match &self.document {
            Some(document) => Anchor::passage(document.clone(), None, self.text.clone()),
            None => Anchor::Post { id: self.post.clone().unwrap_or_default() },
        }
    }

    fn item(&self) -> ReviewItem {
        ReviewItem {
            id: ItemId::new(self.id.clone()),
            network_id: NetworkId::new(NETWORK),
            subject: Subject::Anchored { anchor: self.anchor(), side: self.side, written: self.written.clone() },
            tags: self.tags.clone(),
            created_at: self.at,
            schedule: ItemSchedule::new_item(day(self.at)),
            suspended: false,
            retired: false,
        }
    }
}

/// Saves the items with their answers replayed.
pub(super) fn add(rows: Vec<ItemRow>, vault: &Vault) -> Result<()> {
    let policy = Policy::with_retention_percent(RETENTION);
    let mut items = Vec::new();
    for row in rows {
        let mut item = row.item();
        for (at, grade) in &row.answers {
            let answer = Answer { item_id: item.id.clone(), grade: *grade, mode: ReviewMode::Review, confidence: None, correct: None };
            let (next, entry) = apply_answer(&item, &answer, *at, day(*at), &policy);
            vault.append_review_entry(entry)?;
            item = next;
        }
        items.push(item);
    }
    vault.save_review_items(items)
}
