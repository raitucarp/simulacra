//! Property keys: how a typed key is cleaned, the starter set, and the suggestions offered
//! while typing one (keys already used first, the most used first, then the starters).

use std::collections::HashMap;

/// Longest key, in characters (after cleaning).
pub const MAX_KEY_CHARS: usize = 40;

/// The keys every vault starts with, as stored (English, lower case).
pub const STARTER_KEYS: [&str; 10] = ["source", "evidence", "counterargument", "example", "inspired by", "answers", "next", "previous", "part of", "see also"];

/// One key of the starter set; its locale key is `properties.key.<slug>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StarterKey {
    /// The key as stored.
    pub key: &'static str,
    /// The key with `_` for spaces (locale keys, icons, element ids).
    pub slug: &'static str,
}

const SLUGS: [&str; 10] = ["source", "evidence", "counterargument", "example", "inspired_by", "answers", "next", "previous", "part_of", "see_also"];

/// The starter key `key` is (after cleaning), if it is one.
pub fn starter_key(key: &str) -> Option<StarterKey> {
    let key = clean_key(key);
    STARTER_KEYS.iter().zip(SLUGS).find(|(starter, _)| **starter == key).map(|(key, slug)| StarterKey { key, slug })
}

/// `key` as stored: trimmed, lower case, inner whitespace and `_`/`-` runs as one space, and
/// cut to [`MAX_KEY_CHARS`]. An empty result means no key.
pub fn clean_key(key: &str) -> String {
    let spaced: String = key.chars().map(|c| if c == '_' || c == '-' { ' ' } else { c }).collect();
    let joined = spaced.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    joined.chars().take(MAX_KEY_CHARS).collect::<String>().trim_end().to_string()
}

/// Whether the stored `key` is what `wanted` names (cleaned the same way).
pub fn key_matches(key: &str, wanted: &str) -> bool {
    clean_key(key) == clean_key(wanted)
}

/// The keys to suggest for `typed`: the keys in `used` (the most used first, ties by name),
/// then the starters not used yet, each kept when it contains what is typed; at most `limit`.
pub fn suggest_keys<'a>(used: impl IntoIterator<Item = &'a str>, typed: &str, limit: usize) -> Vec<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for key in used {
        let key = clean_key(key);
        if !key.is_empty() {
            *counts.entry(key).or_default() += 1;
        }
    }
    let mut ranked: Vec<(String, usize)> = counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let starters: Vec<String> = STARTER_KEYS.iter().map(|key| key.to_string()).filter(|key| !ranked.iter().any(|(used, _)| used == key)).collect();
    let typed = clean_key(typed);
    ranked.into_iter().map(|(key, _)| key).chain(starters).filter(|key| key.contains(&typed)).take(limit).collect()
}
