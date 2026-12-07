//! Overlays: read-only lenses that tint the text: readability, rhythm and stress, sound, and
//! repetition.

use super::super::words::{is_stopword, sentences, syllables, word_spans};
use super::sound::sound_marks;
use super::{Mark, MarkKind};
use std::collections::HashMap;

/// Flesch reading ease: base, words-per-sentence and syllables-per-word weights.
const FLESCH: (f64, f64, f64) = (206.835, 1.015, 84.6);
/// Fewest words a sentence needs for an ease score.
const MIN_WORDS: usize = 3;
/// Stress of a function word, and per syllable of a content word.
const LIGHT: u8 = 20;
const PER_SYLLABLE: u8 = 35;
/// Shortest word counted as a repetition, and level per repeat.
const MIN_REPEAT_LETTERS: usize = 3;
const PER_REPEAT: u8 = 30;

/// A lens over the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Overlay {
    #[default]
    Readability,
    Rhythm,
    Sound,
    Repetition,
}

impl Overlay {
    pub const ALL: [Self; 4] = [Self::Readability, Self::Rhythm, Self::Sound, Self::Repetition];

    /// Stable key (locale keys `studio.overlay.<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Readability => "readability",
            Self::Rhythm => "rhythm",
            Self::Sound => "sound",
            Self::Repetition => "repetition",
        }
    }

    /// Its marks on `text`.
    pub fn marks(self, text: &str) -> Vec<Mark> {
        match self {
            Self::Readability => readability(text),
            Self::Rhythm => rhythm(text),
            Self::Sound => sound_marks(text),
            Self::Repetition => repetition(text),
        }
    }
}

/// Each sentence of three words or more, at its Flesch reading ease.
fn readability(text: &str) -> Vec<Mark> {
    let spans = word_spans(text);
    sentences(text)
        .into_iter()
        .filter_map(|sentence| {
            let words: Vec<&str> = spans.iter().filter(|(range, _)| range.start >= sentence.start && range.end <= sentence.end).map(|(_, word)| *word).collect();
            if words.len() < MIN_WORDS {
                return None;
            }
            let per_word = words.iter().map(|word| syllables(word)).sum::<usize>() as f64 / words.len() as f64;
            let ease = FLESCH.0 - FLESCH.1 * words.len() as f64 - FLESCH.2 * per_word;
            Some(Mark::new(sentence, MarkKind::Ease, ease.round().clamp(0.0, 100.0) as u8))
        })
        .collect()
}

/// Every word at the stress it carries: function words light, content words by syllables.
fn rhythm(text: &str) -> Vec<Mark> {
    word_spans(text)
        .into_iter()
        .map(|(range, word)| {
            let stress = if is_stopword(&word.to_lowercase()) { LIGHT } else { (syllables(word) as u8).saturating_mul(PER_SYLLABLE) };
            Mark::new(range, MarkKind::Stress, stress)
        })
        .collect()
}

/// Every content word used more than once, hotter the more it repeats.
fn repetition(text: &str) -> Vec<Mark> {
    let spans = word_spans(text);
    let mut counts: HashMap<String, usize> = HashMap::new();
    for (_, word) in &spans {
        *counts.entry(word.to_lowercase()).or_default() += 1;
    }
    spans
        .into_iter()
        .filter_map(|(range, word)| {
            let lower = word.to_lowercase();
            let count = counts[&lower];
            (count > 1 && !is_stopword(&lower) && lower.chars().count() >= MIN_REPEAT_LETTERS).then(|| Mark::new(range, MarkKind::Repetition, (count as u8).saturating_mul(PER_REPEAT)))
        })
        .collect()
}
