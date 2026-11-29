//! What surrounds the demo's posts: documents and collections, the saved shelf, reactions, the
//! review deck with its history, and later touches of posts (garden, series, ticks, an edit).

use super::records::{Sheet, PRACTICE};
use super::{review, touches};
use crate::domain::data::saved::{Bookmark, CollectionEntry, ItemRef};
use crate::domain::document::{CatalogueRecord, Collection, CollectionId, DocumentId};
use crate::domain::{GroundingDocument, NetworkId, PostId, ProfileId};
use crate::error::Result;
use crate::state::AppState;
use crate::storage::Vault;
use jiff::Timestamp;
use serde::Deserialize;

#[derive(Deserialize)]
struct DocumentRow {
    id: String,
    net: NetworkId,
    title: String,
    at: Timestamp,
    content: String,
    record: CatalogueRecord,
}

/// An item of a collection: a post or a document.
#[derive(Deserialize)]
struct ShelfRow {
    collection: CollectionId,
    #[serde(default)]
    post: Option<PostId>,
    #[serde(default)]
    document: Option<String>,
    note: String,
    at: Timestamp,
}

impl ShelfRow {
    fn entry(self, position: usize) -> Option<CollectionEntry> {
        let item = self.post.map(ItemRef::Post).or(self.document.map(|id| ItemRef::Document(DocumentId::new(id))))?;
        Some(CollectionEntry { collection: self.collection, item, position: position as i64, note: self.note, added_at: self.at })
    }
}

pub(super) fn add(state: &mut AppState, vault: &Vault, now: Timestamp) -> Result<()> {
    let sheet = Sheet::read(PRACTICE, now)?;
    sheet.rows::<Collection>("collections")?.iter().try_for_each(|collection| vault.save_collection(collection))?;
    for row in sheet.rows::<DocumentRow>("documents")? {
        let document = GroundingDocument::new(row.id, row.net, row.title, row.content).with_record(row.record);
        vault.save_document(&GroundingDocument { created_at: row.at, ..document })?;
    }
    saved(&sheet, vault)?;
    for (post, profile, emoji, at) in sheet.rows::<(PostId, ProfileId, String, Timestamp)>("reactions")? {
        state.add_reaction_as(&post, &profile, &emoji, at);
    }
    review::add(sheet.rows("items")?, vault)?;
    sheet.rows::<touches::Touch>("touches")?.into_iter().try_for_each(|touch| touch.apply(state, now))
}

fn saved(sheet: &Sheet, vault: &Vault) -> Result<()> {
    for (post, created_at) in sheet.rows::<(PostId, Timestamp)>("bookmarks")? {
        vault.save_bookmark(Bookmark { post, created_at })?;
    }
    let entries = sheet.rows::<ShelfRow>("shelf")?.into_iter().enumerate().filter_map(|(position, row)| row.entry(position));
    vault.save_collection_entries(entries.collect())
}
