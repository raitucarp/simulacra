//! Sound: alliteration (content words close together opening on the same consonant) and
//! assonance (close content words sharing their first vowel sound).

use super::super::words::{is_stopword, sentences, word_spans};
use super::{Mark, MarkKind};
use std::ops::Range;

/// How many content words ahead a sound may echo.
const WINDOW: usize = 3;
const VOWELS: &str = "aeiouy";
const LEVEL: u8 = 80;

/// The content words of each sentence, lowercased with their ranges.
fn content_words(text: &str) -> Vec<Vec<(Range<usize>, String)>> {
    let spans = word_spans(text);
    sentences(text)
        .into_iter()
        .map(|sentence| spans.iter().filter(|(range, word)| range.start >= sentence.start && range.end <= sentence.end && !is_stopword(&word.to_lowercase())).map(|(range, word)| (range.clone(), word.to_lowercase())).collect())
        .collect()
}

/// The first vowel group of `word` ("rain" → "ai").
fn vowel_sound(word: &str) -> Option<String> {
    let start = word.find(|c: char| VOWELS.contains(c))?;
    let group: String = word[start..].chars().take_while(|c| VOWELS.contains(*c)).collect();
    Some(group)
}

/// Marks every word that echoes, by `key`, a word within the window after it.
fn echoes(text: &str, kind: MarkKind, key: fn(&str) -> Option<String>) -> Vec<Mark> {
    let mut marked: Vec<Range<usize>> = Vec::new();
    for words in content_words(text) {
        for (at, (range, word)) in words.iter().enumerate() {
            let Some(sound) = key(word) else { continue };
            for (other, other_word) in words.iter().skip(at + 1).take(WINDOW) {
                if key(other_word).as_ref() == Some(&sound) {
                    marked.extend([range.clone(), other.clone()]);
                }
            }
        }
    }
    marked.sort_by_key(|range| range.start);
    marked.dedup();
    marked.into_iter().map(|range| Mark::new(range, kind, LEVEL)).collect()
}

/// Alliteration and assonance marks of `text`.
pub(super) fn sound_marks(text: &str) -> Vec<Mark> {
    let consonant = |word: &str| word.chars().next().filter(|c| c.is_alphabetic() && !VOWELS.contains(*c)).map(String::from);
    let mut marks = echoes(text, MarkKind::Alliteration, consonant);
    marks.extend(echoes(text, MarkKind::Assonance, vowel_sound));
    marks
}
