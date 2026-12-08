//! Keyness (which words a text uses more than a reference text, by log-likelihood) and
//! collocations (which content words keep company within a few words of each other).

use super::super::super::metrics::Metrics;
use super::super::super::text::{is_function_word, tally, words};
use std::collections::HashMap;

/// How near two words must stand to count as keeping company.
const SPAN: usize = 3;

/// The `top` words of `text` most over-used against `reference` (Dunning's log-likelihood).
pub fn keyness(text: &str, reference: &str, top: usize) -> Metrics {
    let (focus, base) = (counted(text), counted(reference));
    let (focus_total, base_total) = (total(&focus), total(&base));
    if focus_total == 0.0 {
        return Metrics::default();
    }
    let mut scored: Vec<(String, f64)> = focus
        .iter()
        .filter(|(word, _)| !is_function_word(word))
        .filter_map(|(word, &a)| {
            let b = base.get(word).copied().unwrap_or(0.0);
            let over = a / focus_total > b / base_total.max(1.0);
            over.then(|| (word.clone(), log_likelihood(a, b, focus_total, base_total)))
        })
        .collect();
    scored.sort_by(|x, y| y.1.total_cmp(&x.1).then(x.0.cmp(&y.0)));
    scored.into_iter().take(top).fold(Metrics::default(), |metrics, (word, value)| metrics.term(word, value))
}

fn counted(text: &str) -> HashMap<String, f64> {
    tally(words(text)).into_iter().map(|(word, count)| (word, count as f64)).collect()
}

fn total(counts: &HashMap<String, f64>) -> f64 {
    counts.values().sum()
}

/// Dunning's G² for a word seen `a` times in `c` words and `b` times in `d` words.
fn log_likelihood(a: f64, b: f64, c: f64, d: f64) -> f64 {
    let e1 = c * (a + b) / (c + d);
    let e2 = d * (a + b) / (c + d);
    let term = |observed: f64, expected: f64| if observed > 0.0 && expected > 0.0 { observed * (observed / expected).ln() } else { 0.0 };
    2.0 * (term(a, e1) + term(b, e2))
}

/// The `top` pairs of content words most often found within a few words of each other.
pub fn collocations(text: &str, top: usize) -> Metrics {
    let all = words(text);
    let mut pairs = Vec::new();
    for (index, word) in all.iter().enumerate() {
        if is_function_word(word) {
            continue;
        }
        for other in all.iter().skip(index + 1).take(SPAN).filter(|other| !is_function_word(other) && *other != word) {
            let (first, second) = if word < other { (word, other) } else { (other, word) };
            pairs.push(format!("{first} + {second}"));
        }
    }
    tally(pairs).into_iter().filter(|(_, count)| *count > 1).take(top).fold(Metrics::default(), |metrics, (pair, count)| metrics.term(pair, count as f64))
}
