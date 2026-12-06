//! Salience: how much each content word stands out (frequency, length, sentence-final
//! position), and each sentence's mean.

use super::super::words::{is_stopword, sentences, word_spans};
use std::collections::HashMap;
use std::ops::Range;

/// Extra weight of a word that ends its sentence (end focus).
const END_FOCUS: f64 = 0.5;
/// Letters that double a word's length weight.
const LENGTH_SCALE: f64 = 8.0;

/// Every content word's range and raw salience.
pub(super) fn word_weights(text: &str) -> Vec<(Range<usize>, f64)> {
    let spans = word_spans(text);
    let mut counts: HashMap<String, usize> = HashMap::new();
    for (_, word) in &spans {
        *counts.entry(word.to_lowercase()).or_default() += 1;
    }
    let ends: Vec<usize> = sentences(text).iter().filter_map(|sentence| spans.iter().rev().find(|(range, _)| range.end <= sentence.end && range.start >= sentence.start).map(|(range, _)| range.start)).collect();
    spans
        .iter()
        .filter(|(_, word)| !is_stopword(&word.to_lowercase()))
        .map(|(range, word)| {
            let count = counts[&word.to_lowercase()] as f64;
            let length = 1.0 + word.chars().count() as f64 / LENGTH_SCALE;
            let focus = if ends.contains(&range.start) { 1.0 + END_FOCUS } else { 1.0 };
            (range.clone(), count * length * focus)
        })
        .collect()
}

/// Every sentence's range and the mean salience of its content words.
pub(super) fn sentence_weights(text: &str) -> Vec<(Range<usize>, f64)> {
    let words = word_weights(text);
    sentences(text)
        .into_iter()
        .map(|sentence| {
            let inside: Vec<f64> = words.iter().filter(|(range, _)| range.start >= sentence.start && range.end <= sentence.end).map(|(_, weight)| *weight).collect();
            let mean = if inside.is_empty() { 0.0 } else { inside.iter().sum::<f64>() / inside.len() as f64 };
            (sentence, mean)
        })
        .collect()
}
