//! The Versions place's data: every version event of every versioned post of the active
//! network, newest first. A post joins the stream once its edits are kept as versions; posts
//! kept outside `posts` (rules, publications) join through [`AppState::versioned_posts`].
//! A publication and a frame board follow a text of their own ([`AppState::history_text`]):
//! what they hold changes without their own text changing.

use super::post_versions::{next_version, VersionStep};
use super::AppState;
use crate::domain::data::history::stream::{events_of, sort_newest_first, VersionAuthor, VersionEvent};
use crate::domain::data::history::{is_real_edit, version_list, Bump, Revision, RevisionSubject};
use crate::domain::post::PostKind;
use crate::domain::{Post, PostId};
use jiff::Timestamp;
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

/// Whether the versions of `post` are read, never brought back: a publication and a frame
/// board keep versions of what they hold (not of their own text), a rule's sentence goes with
/// its settings. Their timeline opens in the Versions place.
pub fn read_only_history(post: &Post) -> bool {
    matches!(post.kind, PostKind::Publication(_) | PostKind::Frame(_) | PostKind::Rule(_))
}

/// Keeps `before` (what `post` read as) as a version when `after` (what it reads as now)
/// differs, making `post` show the next one; the revision to store with it.
pub(super) fn snapshot_version(post: &mut Post, before: &str, after: &str, revisions: &[Revision], now: Timestamp) -> Option<Revision> {
    if !is_real_edit(before, after) {
        return None;
    }
    let shown = Post { content: before.to_string(), ..post.clone() };
    let step = VersionStep { bump: Bump::between(before, after), note: String::new(), base: None };
    Some(next_version(&shown, post, step, revisions, now))
}

impl AppState {
    /// Every post whose versions the stream lists, in the active network: the posts (frames
    /// and every other kind live among them), then the rules and the publications.
    pub fn versioned_posts(&self) -> impl Iterator<Item = &Post> {
        let rules = self.rules.rules().map(|(post, _)| post);
        let publications = self.publications.posts().iter();
        self.posts.iter().chain(rules).chain(publications).filter(|post| post.network_id == self.active_network_id)
    }

    /// The text the versions of `post` follow: its own text, a publication's title and
    /// contents, a frame's question and pieces in board order.
    pub fn history_text(&self, post: &Post) -> String {
        match &post.kind {
            PostKind::Publication(spec) => self.publication_text(post, spec),
            PostKind::Frame(_) => self.frame_text(post),
            _ => post.content.clone(),
        }
    }

    /// Who wrote `post`, as the stream filters it.
    pub fn version_author(&self, post: &Post) -> VersionAuthor {
        VersionAuthor { id: post.author_id.clone(), agent: !self.author_of(post).is_human_persona() }
    }

    fn events_with(&self, post: &Post, kept: &[Revision]) -> Vec<VersionEvent> {
        let versions = version_list("", &self.history_text(post), post.extras.head.as_ref(), kept);
        let mut events = events_of(&post.id, &self.version_author(post), &opening_words(&post.content), &versions);
        events.iter_mut().for_each(|event| event.kind = post.kind.kind_key());
        events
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
