//! The posts a publication's book reads: each at the version it shows or is pinned to, with
//! its author, pictures, embedded link, quoted post and margin replies (as footnotes). A
//! locked post is never read: its text is sealed.

use super::super::AppState;
use crate::domain::data::export::bundle_images;
use crate::domain::data::history::SemVer;
use crate::domain::publish::{Book, BookSource, SourcePost};
use crate::domain::{Post, PostId};
use jiff::Timestamp;

impl AppState {
    /// The version post `id` shows now (`1.0.0` for a post never edited).
    pub fn shown_version(&self, id: &PostId) -> SemVer {
        self.get_post(id).and_then(|post| post.extras.head.as_ref().map(|head| head.version)).unwrap_or_default()
    }

    /// Publication `id` read into a book numbered `version`.
    pub fn publication_book(&self, id: &PostId, version: SemVer, at: Timestamp) -> Option<Book> {
        let spec = self.publications.spec(id)?;
        Some(Book::read(id.as_str(), spec, self, version, at))
    }

    fn source_post(&self, post: &Post, version: Option<SemVer>) -> Option<SourcePost> {
        let text = self.version_text(post.id.as_str(), version)?.to_string();
        let quoted = post.quote_id.as_ref().and_then(|id| self.get_post(id)).filter(|q| !q.is_locked()).map(|q| (q.content.clone(), self.author_of(q).name.clone()));
        let margin = self.margin_notes(&post.id).into_iter().filter_map(|note| {
            let reply = self.get_post(&note.reply)?;
            Some((note.quote, reply.content.clone(), self.author_of(reply).name.clone()))
        });
        Some(SourcePost {
            text,
            author: self.author_of(post).name.clone(),
            at: Some(post.created_at),
            version: version.unwrap_or_else(|| self.shown_version(&post.id)),
            images: bundle_images(post),
            link: post.link_url.clone(),
            quoted,
            margin: margin.collect(),
        })
    }
}

impl BookSource for AppState {
    fn post(&self, id: &PostId, version: Option<SemVer>) -> Option<SourcePost> {
        self.get_post(id).filter(|post| !post.is_locked()).and_then(|post| self.source_post(post, version))
    }
}
