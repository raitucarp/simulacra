//! Analysis: measurements of a text: counts, readability, sentiment, keyness against a
//! reference text, a concordance, collocations, and a style fingerprint.

mod keyness;
mod kwic;
mod style;

pub use keyness::{collocations, keyness};
pub use kwic::concordance;
pub use style::fingerprint;

use super::super::kind::NodeKind;
use super::super::metrics::Metrics;
use super::super::text::{content_words, sentences, tally, words};
use super::super::value::Value;
use super::sentiment::{mood, score};
use super::Args;
use crate::domain::readability::{readability, ReadingLanguage};

/// How many frequent words the word count lists.
const TOP_WORDS: usize = 5;

pub(super) fn run(args: &Args) -> Vec<Value> {
    let text = args.text(0);
    let node = args.node;
    match node.kind {
        NodeKind::WordCount => vec![Value::Metrics(counts(&text))],
        NodeKind::Readability => {
            let metrics = reading(&text, &node.text("language"));
            vec![Value::Number(metrics.get("ease").unwrap_or_default()), Value::Metrics(metrics)]
        }
        NodeKind::Sentiment => {
            let value = score(&text);
            vec![Value::Number(value), Value::Choice(mood(value).to_string()), Value::Metrics(Metrics::default().stat("sentiment", value))]
        }
        NodeKind::Keyness => vec![Value::Metrics(keyness(&text, &args.text(1), node.count("top")))],
        NodeKind::Concordance => vec![Value::Fragments(concordance(&text, &node.text("keyword"), node.count("width")))],
        NodeKind::Collocations => vec![Value::Metrics(collocations(&text, node.count("top")))],
        _ => {
            let style = fingerprint(&text);
            let metrics = style.metrics();
            vec![Value::Style(style), Value::Metrics(metrics)]
        }
    }
}

/// Words, sentences, characters, distinct words, and the most frequent content words.
pub fn counts(text: &str) -> Metrics {
    let all = words(text);
    let distinct = all.iter().collect::<std::collections::HashSet<_>>().len();
    let base = Metrics::default()
        .stat("words", all.len() as f64)
        .stat("sentences", sentences(text).len() as f64)
        .stat("characters", text.chars().count() as f64)
        .stat("distinct", distinct as f64);
    tally(content_words(text)).into_iter().take(TOP_WORDS).fold(base, |metrics, (word, count)| metrics.term(word, count as f64))
}

/// The readability of `text` for a reader of `language` (empty when too short to score).
pub fn reading(text: &str, language: &str) -> Metrics {
    let Some(score) = readability(text, ReadingLanguage::from_code(language)) else {
        return Metrics::default();
    };
    let base = Metrics::default().stat("ease", score.ease).stat("score", score.value).stat("words_per_sentence", score.counts.words_per_sentence());
    match score.grade {
        Some(grade) => base.stat("grade", grade),
        None => base,
    }
}
