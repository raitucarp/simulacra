//! Ranking what the popover offers: exact matches, then names starting with the query, then a
//! word starting with it, then anything containing it; ties keep the order the source gave
//! (most used tags, newest posts).

use super::trigger::TriggerKind;
use crate::domain::Profile;

/// The most rows the popover shows.
pub const MAX_CANDIDATES: usize = 6;

/// One thing the popover can insert.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub kind: TriggerKind,
    /// The token it puts in place of what is typed: `@handle`, `#Tag`, `[[post_id]]`.
    pub insert: String,
    /// The row's first line: a name, a tag, a post's opening words.
    pub title: String,
    /// The row's second line: a handle, how often a tag is used, who wrote a post and when.
    pub detail: String,
    /// What the query is matched against (the title and insert are always included).
    pub keys: Vec<String>,
    /// The face shown beside an agent or a post's author.
    pub avatar: Option<Profile>,
}

/// The best of `candidates` for `query`, at most [`MAX_CANDIDATES`].
pub fn rank(candidates: &[Candidate], query: &str) -> Vec<Candidate> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return candidates.iter().take(MAX_CANDIDATES).cloned().collect();
    }
    let mut scored: Vec<(u8, usize)> = candidates.iter().enumerate().filter_map(|(index, candidate)| score(candidate, &query).map(|score| (score, index))).collect();
    scored.sort();
    scored.into_iter().take(MAX_CANDIDATES).map(|(_, index)| candidates[index].clone()).collect()
}

/// How well `candidate` fits the lower-cased `query`: lower is better, `None` is no fit.
fn score(candidate: &Candidate, query: &str) -> Option<u8> {
    let insert = candidate.insert.trim_start_matches(['@', '#', '[']).trim_end_matches(']');
    std::iter::once(insert).chain(std::iter::once(candidate.title.as_str())).chain(candidate.keys.iter().map(String::as_str)).filter_map(|key| key_score(&key.to_lowercase(), query)).min()
}

fn key_score(key: &str, query: &str) -> Option<u8> {
    let key = key.trim_start_matches(['@', '#']);
    if key == query {
        Some(0)
    } else if key.starts_with(query) {
        Some(1)
    } else if key.split(|c: char| !c.is_alphanumeric()).any(|word| word.starts_with(query)) {
        Some(2)
    } else if key.contains(query) {
        Some(3)
    } else {
        None
    }
}
