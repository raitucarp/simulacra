//! The style fingerprint: sentence and word length, variety, pauses, questions, and the
//! function words a writer leans on (the classic marks of stylometry).

use super::super::super::metrics::StyleProfile;
use super::super::super::text::{is_function_word, sentences, tally, words};

/// How many function words the fingerprint keeps.
const FUNCTION_WORDS_KEPT: usize = 5;
const PAUSES: &[char] = &[',', ';', '—', '–', ':'];

/// The fingerprint of `text`.
pub fn fingerprint(text: &str) -> StyleProfile {
    let all = words(text);
    let lines = sentences(text);
    if all.is_empty() {
        return StyleProfile::default();
    }
    let sentence_count = lines.len().max(1) as f64;
    let letters: usize = all.iter().map(|word| word.chars().count()).sum();
    let distinct = all.iter().collect::<std::collections::HashSet<_>>().len();
    let pauses = text.chars().filter(|c| PAUSES.contains(c)).count();
    let questions = lines.iter().filter(|line| line.trim_end().ends_with('?')).count();
    let function_words = tally(all.iter().filter(|word| is_function_word(word)).cloned()).into_iter().take(FUNCTION_WORDS_KEPT).map(|(word, _)| word).collect();
    StyleProfile {
        words_per_sentence: all.len() as f64 / sentence_count,
        letters_per_word: letters as f64 / all.len() as f64,
        variety: distinct as f64 / all.len() as f64,
        pauses_per_sentence: pauses as f64 / sentence_count,
        questions: questions as f64 / sentence_count,
        function_words,
    }
}
