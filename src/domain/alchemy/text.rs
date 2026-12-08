//! Shared text handling for the nodes: words, sentences and function words.

use crate::domain::readability::counts;

/// Function words: frequent, topic-free, and telling of style (the fingerprint counts them).
pub const FUNCTION_WORDS: &[&str] = &[
    "the", "a", "an", "and", "or", "but", "of", "to", "in", "on", "at", "by", "for", "with", "from", "as", "is", "are", "was", "were", "be",
    "it", "its", "that", "this", "which", "who", "i", "you", "he", "she", "we", "they", "me", "him", "her", "us", "them", "my", "your",
    "his", "our", "their", "not", "no", "so", "if", "then", "than", "there", "here", "what", "when", "where", "how", "all", "some", "do",
    "does", "did", "have", "has", "had", "will", "would", "can", "could", "should", "may", "might", "must", "just", "very", "into", "out",
    "up", "about", "over", "again", "only", "own", "too", "more", "most", "such", "these", "those", "am", "been", "being",
];

/// The words of `text`, lower case, without punctuation, links, mentions or tags.
pub fn words(text: &str) -> Vec<String> {
    counts::words(text).map(str::to_lowercase).collect()
}

/// The words of `text` as written (case kept), for cutting up.
pub fn raw_words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

/// The sentences of `text`.
pub fn sentences(text: &str) -> Vec<String> {
    crate::domain::embedding::sentence::split_sentences(text).into_iter().map(str::to_string).collect()
}

/// Whether `word` (lower case) is a function word.
pub fn is_function_word(word: &str) -> bool {
    FUNCTION_WORDS.contains(&word)
}

/// The content words of `text` (lower case, function words and very short words left out).
pub fn content_words(text: &str) -> Vec<String> {
    words(text).into_iter().filter(|word| !is_function_word(word) && word.chars().count() > 2).collect()
}

/// Trimmed, non-empty pieces of `parts`.
pub fn kept(parts: impl IntoIterator<Item = String>) -> Vec<String> {
    parts.into_iter().map(|part| part.trim().to_string()).filter(|part| !part.is_empty()).collect()
}

/// Whether any of `cues` occurs in `lower` (a lower-case text) as a whole word or phrase.
pub fn has_cue(lower: &str, cues: &[&str]) -> bool {
    let wordy = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    cues.iter().any(|cue| {
        let (starts, ends) = (wordy(cue.chars().next()), wordy(cue.chars().next_back()));
        lower.match_indices(cue).any(|(at, _)| {
            let before = lower[..at].chars().next_back();
            let after = lower[at + cue.len()..].chars().next();
            !(starts && wordy(before)) && !(ends && wordy(after))
        })
    })
}

/// Counts of each distinct item of `items`, most frequent first (ties in first-seen order).
pub fn tally(items: impl IntoIterator<Item = String>) -> Vec<(String, usize)> {
    let mut seen: std::collections::HashMap<String, (usize, usize)> = std::collections::HashMap::new();
    for item in items {
        let next = seen.len();
        seen.entry(item).or_insert((next, 0)).1 += 1;
    }
    let mut counts: Vec<(String, usize, usize)> = seen.into_iter().map(|(item, (first, count))| (item, first, count)).collect();
    counts.sort_by(|a, b| b.2.cmp(&a.2).then(a.1.cmp(&b.1)));
    counts.into_iter().map(|(item, _, count)| (item, count)).collect()
}
