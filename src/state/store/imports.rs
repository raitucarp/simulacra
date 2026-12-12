//! Taking an import back (U-10): its posts, its vault document and the kept original, in one
//! go, from the Undo toast after the import or from "Undo import" on the document later.

use super::AppState;
use crate::domain::document::record::OriginKind;
use crate::domain::post::{PostOrigin, SourceKind};
use crate::domain::PostId;
use crate::error::{AppError, Result};
use std::collections::HashSet;

impl AppState {
    /// Whether document `doc_id` came from an import (so "Undo import" can take it back).
    pub fn is_imported_document(&self, doc_id: &str) -> bool {
        self.documents.iter().any(|doc| doc.id == doc_id && doc.record.provenance.origin == OriginKind::Import)
    }

    /// The posts an import made from document `doc_id`: imported posts that cite it.
    pub fn import_posts_of(&self, doc_id: &str) -> Vec<PostId> {
        let cites = |post: &&crate::domain::Post| post.extras.origin == Some(PostOrigin::Import) && post.extras.sources.iter().any(|source| source.kind == SourceKind::VaultDoc && source.id == doc_id);
        self.posts.iter().filter(cites).map(|post| post.id.clone()).collect()
    }

    /// Removes the posts `ids` with one queued write and one index rebuild (an import's posts
    /// only reply to each other, so no counter outside them changes).
    pub fn remove_posts(&mut self, ids: &[PostId]) {
        if ids.is_empty() {
            return;
        }
        if let Some(ref db) = self.db {
            let doomed = ids.to_vec();
            let _ = db.write(move |db| doomed.iter().try_for_each(|id| db.delete_post_with_reposts(id)));
        }
        let gone: HashSet<&PostId> = ids.iter().collect();
        self.posts.retain(|post| !gone.contains(&post.id));
        for id in ids {
            self.reactions.forget(id);
        }
        self.rebuild_indices();
        self.sync_network_counts();
    }

    /// Undoes the import of document `doc_id`: its posts, the document and its kept original
    /// (unless another document keeps the same file). The number of posts removed.
    pub fn undo_import(&mut self, doc_id: &str) -> Result<usize> {
        if !self.is_imported_document(doc_id) {
            return Err(AppError::DatabaseError(format!("document '{doc_id}' was not imported")));
        }
        let posts = self.import_posts_of(doc_id);
        self.remove_posts(&posts);
        let original = self.documents.iter().find(|doc| doc.id == doc_id).map(|doc| doc.record.provenance.original.clone()).unwrap_or_default();
        self.delete_document(doc_id)?;
        let shared = self.documents.iter().any(|doc| doc.record.provenance.original == original);
        if !original.is_empty() && !shared {
            let _ = std::fs::remove_file(self.media_dir().join(crate::import::apply::IMPORTS_DIR_NAME).join(&original));
        }
        Ok(posts.len())
    }
}
