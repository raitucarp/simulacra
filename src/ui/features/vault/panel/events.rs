//! What the vault asks the shell to do to the store.

use crate::domain::document::record::{CatalogueRecord, Reading};
use crate::domain::PostId;

/// What the editor asks the store to save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorSubmission {
    /// The edited document (none to add a new one).
    pub editing: Option<String>,
    pub title: String,
    pub content: String,
    /// The record without subjects and collections (filled from the lists below).
    pub record: CatalogueRecord,
    pub subject_labels: Vec<String>,
    pub collection_names: Vec<String>,
}

/// Requests the shell carries out on the store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultEvent {
    Save(EditorSubmission),
    Delete(String),
    /// Pick a file and add it to the vault.
    Import,
    SetReading(String, Reading),
    /// Show a linking post in the timeline.
    OpenPost(PostId),
    /// Learn passages of a document: pick sentences or paragraphs (sb C1b).
    LearnPassages(String),
    /// A connection map of a document's related entries (sb C1b).
    LearnConnections(String),
    /// sb F2: the document's earlier versions (text, title and record).
    History(String),
    /// N7: quote a passage of the document in a post.
    Quote(String),
    /// U-10: take an import back (the document and the posts made from it).
    UndoImport(String),
}
