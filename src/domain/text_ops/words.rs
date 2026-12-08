//! Word and sentence helpers shared by the operators and the lenses.

use crate::domain::readability::syllables::{syllables as count_syllables, SyllableRules};
use std::ops::Range;

pub use crate::domain::data::history::tokens;

/// Marks that end a sentence.
const TERMINATORS: [char; 4] = ['.', '!', '?', '…'];
/// Closing marks that may follow a terminator inside the sentence.
const CLOSERS: [char; 4] = ['"', '\'', ')', '\u{201D}'];
/// Function words: never salient, repeated or alliterating on their own.
const STOPWORDS: &[&str] = &[
    "a", "about", "after", "all", "also", "am", "an", "and", "any", "are", "as", "at", "be", "been", "before", "but", "by", "can", "could", "did", "do", "does", "for", "from", "had", "has", "have", "he",
    "her", "hers", "him", "his", "how", "i", "if", "in", "into", "is", "it", "its", "just", "me", "mine", "more", "my", "no", "not", "of", "on", "one", "or", "our", "out", "she", "so", "some", "than",
    "that", "the", "their", "them", "then", "there", "these", "they", "this", "those", "to", "too", "up", "us", "was", "we", "were", "what", "when", "where", "which", "who", "why", "will", "with", "would",
    "you", "your",
];

/// Whether `token` is a word (starts with a letter or digit).
pub fn is_word(token: &str) -> bool {
    token.chars().next().is_some_and(char::is_alphanumeric)
}

/// Whether the lowercase `word` is a function word.
pub fn is_stopword(word: &str) -> bool {
    STOPWORDS.binary_search(&word).is_ok()
}

/// Estimated syllables of `word` (English rules, at least one).
pub fn syllables(word: &str) -> usize {
    count_syllables(word, SyllableRules::English)
}

/// The words of `text` with their byte ranges.
pub fn word_spans(text: &str) -> Vec<(Range<usize>, &str)> {
    let mut at = 0;
    let mut out = Vec::new();
    for token in tokens(text) {
        if is_word(token) {
            out.push((at..at + token.len(), token));
        }
        at += token.len();
    }
    out
}

/// The byte ranges of `text`'s sentences, leading whitespace left out. A sentence ends at a
/// terminator (with any closing quote) followed by whitespace, or at a line break.
pub fn sentences(text: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    for (index, (at, c)) in chars.iter().enumerate() {
        let next = chars.get(index + 1).map(|(_, c)| *c);
        let terminal = TERMINATORS.contains(c) || (CLOSERS.contains(c) && index > 0 && TERMINATORS.contains(&chars[index - 1].1));
        let ends = *c == '\n' || (terminal && next.is_none_or(char::is_whitespace));
        if ends {
            push_trimmed(text, start..at + c.len_utf8(), &mut out);
            start = at + c.len_utf8();
        }
    }
    push_trimmed(text, start..text.len(), &mut out);
    out
}

fn push_trimmed(text: &str, range: Range<usize>, out: &mut Vec<Range<usize>>) {
    let slice = &text[range.clone()];
    let lead = slice.len() - slice.trim_start().len();
    let trail = slice.len() - slice.trim_end().len();
    if lead + trail < slice.len() {
        out.push(range.start + lead..range.end - trail);
    }
}

/// `word` cased like `model` (all capitals, a capital first letter, or lowercase).
pub fn match_case(model: &str, word: &str) -> String {
    let letters: Vec<char> = model.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.len() > 1 && letters.iter().all(|c| c.is_uppercase()) {
        word.to_uppercase()
    } else if letters.first().is_some_and(|c| c.is_uppercase()) {
        capitalize(word)
    } else {
        word.to_lowercase()
    }
}

/// `text` with its first letter in capitals.
pub fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// `text` with the first letter lowered (unless the word is "I" or all capitals).
pub fn decapitalize(text: &str) -> String {
    let first_word = text.split_whitespace().next().unwrap_or_default();
    if first_word == "I" || first_word.len() > 1 && first_word.chars().all(|c| !c.is_lowercase()) {
        return text.to_string();
    }
    let mut chars = text.chars();
    chars.next().map(|first| first.to_lowercase().chain(chars).collect()).unwrap_or_default()
}

/// `text` after words were taken out: runs of spaces become one, no space before a mark,
/// no doubled commas, no comma before a full stop, and no space at either end of a line.
pub fn tidy(text: &str) -> String {
    let lines: Vec<String> = text.lines().map(tidy_line).collect();
    lines.join("\n").trim().to_string()
}

fn tidy_line(line: &str) -> String {
    let mut out = line.split(' ').filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ");
    for (from, to) in [(" ,", ","), (" .", "."), (" ;", ";"), (" :", ":"), (" !", "!"), (" ?", "?"), (",,", ","), (",.", "."), (", .", "."), ("( ", "("), (" )", ")")] {
        while out.contains(from) {
            out = out.replace(from, to);
        }
    }
    out.trim_start_matches([',', ';', ' ']).trim().to_string()
}
