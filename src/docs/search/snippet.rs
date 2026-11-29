//! The passage a result shows, and the words to mark in it.

use std::ops::Range;

/// Characters of a passage, and how many of them come before the first match.
const LENGTH: usize = 170;
const LEAD: usize = 40;
const ELLIPSIS: char = '…';

/// A passage and the byte ranges that matched.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Snippet {
    pub text: String,
    pub marks: Vec<Range<usize>>,
}

/// Every whole word of `text` that is one of `words` (lower case), as byte ranges.
pub fn marks(text: &str, words: &[String]) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut start = None;
    for (at, c) in text.char_indices().chain([(text.len(), ' ')]) {
        match (c.is_alphanumeric(), start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                if words.iter().any(|word| *word == text[from..at].to_lowercase()) {
                    found.push(from..at);
                }
                start = None;
            }
            _ => {}
        }
    }
    found
}

/// The passage of `text` around its first match with `words`.
pub fn snippet(text: &str, words: &[String]) -> Snippet {
    let first = marks(text, words).first().map_or(0, |range| range.start);
    let start = boundary_before(text, first);
    let end = text[start..].char_indices().nth(LENGTH).map_or(text.len(), |(len, _)| start + len);
    let mut passage = String::new();
    if start > 0 {
        passage.push(ELLIPSIS);
    }
    let shown = &text[start..end];
    let cut = if end < text.len() { shown.rfind(' ').unwrap_or(shown.len()) } else { shown.len() };
    passage.push_str(shown[..cut].trim());
    if end < text.len() {
        passage.push(ELLIPSIS);
    }
    let marks = marks(&passage, words);
    Snippet { text: passage, marks }
}

/// The start of a word at most [`LEAD`] characters before `at`.
fn boundary_before(text: &str, at: usize) -> usize {
    let lead = text[..at].char_indices().rev().nth(LEAD).map_or(0, |(index, _)| index);
    if lead == 0 {
        return 0;
    }
    text[lead..at].find(' ').map_or(at, |space| lead + space + 1)
}
