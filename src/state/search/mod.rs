//! The search executor (Q3): one ranked list of posts for a parsed [`PostQuery`].
//!
//! - **Text** — words (whole, the last as a prefix) and phrases matched by the full-text index (bm25), or in
//!   memory when there is no vault.
//! - **Old versions** (Q6, on request) — posts whose earlier versions match, after the posts
//!   whose current text does; sealed versions of locked posts are never indexed.
//! - **Meaning** — posts ranked by the embedded query, when the caller has them.
//! - **Fusion** — both rankings merge by reciprocal rank, so a post found both ways rises.
//! - **Filters** — `from:` `kind:` `symbol:` `tint:` `has:` `is:` `before:` `after:` and every
//!   negated part narrow the list; a filter-only query lists the matching posts newest first.
//!
//! Rule posts (if-then posts) and publications are searched by their text too, in memory.
//!
//! Only the active network's published and archived posts are searched; scheduled posts stay
//! out until due. A locked post (X2) is never found by its text or meaning (its text is sealed,
//! only the placeholder is stored); it is found only by filters such as `is:locked`.

#[cfg(test)]
mod bench; // Q7: 100 000 posts, run with --ignored
mod dates;
mod filters;
mod fuse;
mod props; mod saved; // post properties; Q5
#[cfg(test)]
mod prop_tests; // post properties
mod text;
#[cfg(test)]
mod tests;

pub use dates::resolve_date;
pub use fuse::RRF_K;

use crate::domain::embedding::{OwnerKind, ScoredOwner};
use crate::domain::search_query::PostQuery;
use crate::domain::PostId;
use crate::state::AppState;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use std::collections::HashMap;

/// Text matches read before filters narrow them.
pub const TEXT_CANDIDATES: usize = 5_000;

/// What to search for.
#[derive(Debug, Clone)]
pub struct SearchRequest<'a> {
    pub query: &'a PostQuery,
    /// Owners ranked by meaning, best first (empty when the query was not embedded).
    pub meaning: &'a [ScoredOwner],
    /// Most hits returned.
    pub limit: usize,
    /// The local day `before:` / `after:` words such as `yesterday` are read from.
    pub today: Date,
    /// The zone a post's day is read in.
    pub tz: TimeZone,
    /// Q6: also match the earlier versions of posts (sealed versions are never indexed).
    pub include_versions: bool,
}

/// One result.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    pub post_id: PostId,
    /// Fused score: higher is better.
    pub score: f64,
    /// Found by its words.
    pub by_text: bool,
    /// Found by its meaning.
    pub by_meaning: bool,
    /// Q6: the earlier version's text it was found in, when only an earlier version matched.
    pub earlier: Option<String>,
}

impl AppState {
    /// The posts answering `request`, best first (none for a blank query).
    pub fn search(&self, request: &SearchRequest<'_>) -> Vec<SearchHit> {
        let query = request.query;
        if query.is_empty() {
            return Vec::new();
        }
        let mut text = text::ranked(self, query);
        let earlier = if request.include_versions { text::earlier(self, query, &text) } else { Vec::new() };
        text.extend(earlier.iter().map(|(id, _)| id.clone()));
        text.extend(text::rules(self, query)); // if-then posts
        let mut earlier: HashMap<PostId, String> = earlier.into_iter().collect();
        let meaning = meaning_ranked(request.meaning);
        let fused = if query.words.is_empty() && query.phrases.is_empty() && meaning.is_empty() {
            fuse::listed(self.current_network_posts().chain(self.network_rules()).map(|post| post.id.clone()))
        } else {
            fuse::fuse(&text, &meaning)
        };
        let when = filters::When { today: request.today, tz: request.tz.clone() };
        fused
            .into_iter()
            .map(|hit| SearchHit { earlier: earlier.remove(&hit.post_id), ..hit })
            .filter(|hit| self.post_or_rule(&hit.post_id).is_some_and(|post| filters::admits(self, post, hit, query, &when)))
            .take(request.limit)
            .collect()
    }
}

/// The posts of a meaning ranking that point the same way, best first.
fn meaning_ranked(scored: &[ScoredOwner]) -> Vec<PostId> {
    scored.iter().filter(|ranked| ranked.owner.kind == OwnerKind::Post && ranked.score > 0.0).map(|ranked| PostId::new(ranked.owner.id.clone())).collect()
}

impl AppState {
    /// If-then posts and publications: the active network's rule and publication posts, kept
    /// off the timeline, which a search finds too.
    pub(super) fn network_rules(&self) -> impl Iterator<Item = &crate::domain::Post> {
        self.rules.posts().iter().chain(self.publications.posts()).filter(|post| post.network_id == self.active_network_id)
    }
}
