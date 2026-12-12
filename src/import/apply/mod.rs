//! The apply step, the only stage with side effects: the vault document (through the
//! adapter), the kept original (size-capped, under the media folder) and the posts (one
//! batch through the vault worker).

mod original;
mod request;

#[cfg(test)]
mod tests;

pub use original::{keep_original, max_bytes, original_path, IMPORTS_DIR_NAME};
pub use request::{vault_entry, ImportRequest, OriginalFile};

use super::plan::{build_posts, effective_post_limit, plan_posts, SourceInfo};
use super::vault_adapter::store_document;
use crate::domain::post::PostOrigin;
use crate::error::Result;
use crate::state::AppState;
use std::path::PathBuf;

/// What an import created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportOutcome {
    pub document_id: String,
    pub title: String,
    pub posts: usize,
    /// Where the original was kept, if it was.
    pub original: Option<PathBuf>,
    /// Why the original was not kept, when keeping failed.
    pub original_error: Option<String>,
}

/// Where the kept original of an import ended up: its path, or why it was not kept (`None`
/// when the preference keeps no originals).
pub type Kept = Option<Result<PathBuf>>;

/// Copies `file` under `media_dir`, refusing files over `max_file_mb`. Safe off the UI thread:
/// it touches only the file system (U-10).
pub fn keep_file(media_dir: &std::path::Path, file: &OriginalFile, max_file_mb: u32) -> Result<PathBuf> {
    let path = original_path(media_dir, &file.sha256, file.extension.as_deref());
    keep_original(&path, &file.bytes, max_bytes(max_file_mb))
}

impl AppState {
    /// Applies an import: stores the document, keeps the original when the preference says
    /// so, then publishes the selected units as posts when asked to.
    pub fn apply_import(&mut self, request: ImportRequest) -> Result<ImportOutcome> {
        let kept = self.keep_requested(&request);
        let (outcome, posts) = self.stage_import(&request, kept)?;
        let posts = self.publish_batch(posts)?;
        Ok(ImportOutcome { posts, ..outcome })
    }

    /// Keeps the request's original when the preference says so.
    pub fn keep_requested(&self, request: &ImportRequest) -> Kept {
        let import = &self.preferences().import;
        request.original.as_ref().filter(|_| import.keep_original).map(|file| keep_file(&self.media_dir(), file, import.max_file_mb))
    }

    /// Stores the document (citing the kept original) and builds the selected units' posts
    /// without publishing them, so the caller can publish them in steps (U-10). The outcome
    /// counts no posts yet.
    pub fn stage_import(&mut self, request: &ImportRequest, kept: Kept) -> Result<(ImportOutcome, Vec<crate::domain::Post>)> {
        let (original, original_error) = match kept {
            Some(Ok(path)) => (Some(path), None),
            Some(Err(err)) => (None, Some(err.to_string())),
            None => (None, None),
        };
        let mut entry = request.entry.clone();
        entry.original_file = original.clone();
        entry.source_name = request.original.as_ref().map(|file| file.name.clone()).unwrap_or_default();
        let document_id = store_document(self, &entry)?;
        let limit = effective_post_limit(self.preferences().writing.post_length_limit);
        let posts = match request.create_posts {
            true => self.build_units(request, &document_id, &entry.title, limit)?,
            false => Vec::new(),
        };
        Ok((ImportOutcome { document_id, title: entry.title, posts: 0, original, original_error }, posts))
    }

    /// Plans and builds the selected units as posts, citing `document_id`.
    fn build_units(&mut self, request: &ImportRequest, document_id: &str, title: &str, limit: usize) -> Result<Vec<crate::domain::Post>> {
        let author = self.ensure_author(&request.author)?;
        let source = SourceInfo { document_id: document_id.to_string(), title: title.to_string(), chapter_titles: request.chapter_titles.clone() };
        let plan = plan_posts(&request.units, &source, limit);
        build_posts(&plan, &author, &self.active_network_id, jiff::Timestamp::now(), PostOrigin::Import, Self::fresh_post_id)
    }
}
