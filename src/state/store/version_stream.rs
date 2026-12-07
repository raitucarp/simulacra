//! The Versions place's data: every version event of every versioned post of the active
//! network, newest first. A post joins the stream once its edits are kept as versions; posts
//! kept outside `posts` join through [`AppState::versioned_posts`].

use super::AppState;
use crate::domain::data::history::stream::{events_of, sort_newest_first, VersionAuthor, VersionEvent};
use crate::domain::data::history::{version_list, Revision, RevisionSubject};
use crate::domain::{Post, PostId};
use std::collections::HashMap;

/// Most characters of a post's opening words in the stream.
const TITLE_CHARS: usize = 72;

/// The opening words of `text`: its first non-empty line, cut at [`TITLE_CHARS`].
pub fn opening_words(text: &str) -> String {
    let line = text.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or_default();
    match line.char_indices().nth(TITLE_CHARS) {
        Some((cut, _)) => format!("{}\u{2026}", line[..cut].trim_end()),
        None => line.to_string(),
    }
}

impl AppState {
    /// Every post whose versions the stream lists, in the active network: the posts (frames
    /// and every other kind live among them), then the rules. Chain any post kept elsewhere.
    pub fn versioned_posts(&self) -> impl Iterator<Item = &Post> {
        let rules = self.rules.rules().map(|(post, _)| post);
        self.posts.iter().chain(rules).filter(|post| post.network_id == self.active_network_id)
    }

    /// Who wrote `post`, as the stream filters it.
    pub fn version_author(&self, post: &Post) -> VersionAuthor {
        VersionAuthor { id: post.author_id.clone(), agent: !self.author_of(post).is_human_persona() }
    }

    fn events_with(&self, post: &Post, kept: &[Revision]) -> Vec<VersionEvent> {
        let versions = version_list("", &post.content, post.extras.head.as_ref(), kept);
        events_of(&post.id, &self.version_author(post), &opening_words(&post.content), &versions)
    }

    /// Every version event of the active network, newest first (none without a vault).
    pub fn version_events(&self) -> Vec<VersionEvent> {
        let all = self.db.as_ref().and_then(|db| db.all_post_revisions().ok()).unwrap_or_default();
        let mut by_post: HashMap<String, Vec<Revision>> = HashMap::new();
        for revision in all {
            if let RevisionSubject::Post(id) = &revision.subject {
                by_post.entry(id.as_str().to_string()).or_default().push(revision);
            }
        }
        let mut events: Vec<VersionEvent> = self.versioned_posts().filter_map(|post| by_post.get(post.id.as_str()).map(|kept| self.events_with(post, kept))).flatten().collect();
        sort_newest_first(&mut events);
        events
    }

    /// The version events of the post `id`, newest first.
    pub fn post_version_events(&self, id: &PostId) -> Vec<VersionEvent> {
        self.versioned_posts().find(|post| &post.id == id).map(|post| self.events_with(post, &self.post_revisions(id))).unwrap_or_default()
    }
}
