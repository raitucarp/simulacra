//! `prop:` in the search (post properties): `prop:source` keeps posts with a `source`
//! property; `prop:source=hard problem` keeps those whose `source` points at a post whose
//! title holds every word. A locked target never matches by its words.

use crate::domain::post::properties::all_properties;
use crate::domain::search_query::PropQuery;
use crate::domain::views::rapid_log::one_line;
use crate::domain::Post;
use crate::state::AppState;

/// Whether `post` has a property `query` names.
pub(super) fn has_property(state: &AppState, post: &Post, query: &PropQuery) -> bool {
    let words: Vec<String> = query.target.as_deref().unwrap_or_default().split_whitespace().map(str::to_lowercase).collect();
    all_properties(post).filter(|property| property.key == query.key).any(|property| {
        words.is_empty() || state.get_post(&property.value).filter(|target| !target.is_locked()).is_some_and(|target| {
            let title = one_line(target).to_lowercase();
            words.iter().all(|word| title.contains(word))
        })
    })
}
