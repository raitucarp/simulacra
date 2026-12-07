use super::super::eval::{Evaluator, NodeState};
use super::super::graph::{AlchemySpec, Pin};
use super::super::kind::NodeKind;
use super::super::metrics::{Label, Metrics};
use super::super::nodes::analysis::{collocations, concordance, counts, fingerprint, keyness, reading};
use super::super::nodes::sentiment::{mood, score};
use super::super::nodes::theory::annotate;
use super::super::params::ParamValue;
use super::super::value::Value;
use super::nodes_text::out;
use super::{set, text, Shelf};
use crate::domain::PostId;

fn terms(metrics: &Metrics) -> Vec<String> {
    metrics.rows.iter().filter_map(|(label, _)| match label {
        Label::Term(term) => Some(term.clone()),
        Label::Stat(_) => None,
    }).collect()
}

#[test]
fn word_counts_count() {
    let metrics = counts("The sea, the sea. The quiet sea!");
    assert_eq!(metrics.get("words"), Some(7.0));
    assert_eq!(metrics.get("sentences"), Some(2.0));
    assert_eq!(metrics.get("distinct"), Some(3.0));
    assert_eq!(terms(&metrics).first().map(String::as_str), Some("sea"));
}

#[test]
fn readability_scores_a_long_enough_text() {
    let metrics = reading("The cat sat on the mat. It was a warm day and the cat was glad.", "en");
    assert!(metrics.get("ease").is_some_and(|ease| ease > 50.0));
    assert!(metrics.get("grade").is_some());
    assert_eq!(reading("Hi.", "en"), Metrics::default());
    let values = out("The cat sat on the mat. It was a warm day.", NodeKind::Readability, &[]);
    assert!(matches!(values[0], Value::Number(ease) if ease > 0.0));
}

#[test]
fn sentiment_leans_and_negation_flips() {
    assert!(score("I love this bright day") > 0.5);
    assert!(score("a cold and bitter night") < -0.5);
    assert!(score("not happy") < 0.0);
    assert_eq!(score("a table"), 0.0);
    assert_eq!((mood(0.9), mood(-0.9), mood(0.0)), ("warm", "cold", "level"));
    let values = out("What a wonderful, kind gift.", NodeKind::Sentiment, &[]);
    assert_eq!(values[1], Value::Choice("warm".into()));
}

#[test]
fn keyness_finds_what_a_text_uses_more() {
    let metrics = keyness("whales whales whales swim in the sea", "the sea is wide and the sky is wide", 3);
    assert_eq!(terms(&metrics).first().map(String::as_str), Some("whales"));
    assert!(!terms(&metrics).contains(&"the".to_string()));
    assert_eq!(keyness("", "anything", 3), Metrics::default());
}

#[test]
fn concordance_sets_the_keyword_in_context() {
    let lines = concordance("a golden key, then another key opened the door", "Key", 2);
    assert_eq!(lines, vec!["a golden [key,] then another".to_string(), "then another [key] opened the".to_string()]);
    assert!(concordance("text", "", 2).is_empty());
}

#[test]
fn collocations_pair_words_that_keep_company() {
    let metrics = collocations("black coffee at dawn. black coffee again. strong black coffee.", 3);
    assert_eq!(terms(&metrics).first().map(String::as_str), Some("black + coffee"));
}

#[test]
fn the_fingerprint_measures_style() {
    let style = fingerprint("Is it you? It is I, and I am here. The end.");
    assert!((style.questions - 1.0 / 3.0).abs() < 1e-9);
    assert!(style.pauses_per_sentence > 0.0);
    assert!(style.function_words.contains(&"it".to_string()));
    assert!(style.variety > 0.0 && style.variety <= 1.0);
    assert_eq!(fingerprint("").words_per_sentence, 0.0);
    let values = out("A short text. Another one.", NodeKind::Fingerprint, &[]);
    assert!(matches!(values[0], Value::Style(_)));
}

#[test]
fn lenses_annotate_sentences_with_their_categories() {
    let story = "The witch stole the child. The boy set out at dawn. He fought the wolf. He returned home.";
    let (lines, metrics) = annotate(story, super::super::nodes::theory::cues::PROPP);
    assert_eq!(lines[0], "[villainy] The witch stole the child.");
    assert_eq!(metrics.get("departure"), Some(1.0));
    assert_eq!(metrics.get("return"), Some(1.0));
    for kind in [NodeKind::Greimas, NodeKind::Genette, NodeKind::Bakhtin, NodeKind::Barthes] {
        let values = out("\"Why?\" she asked. He helped her against the rival. Years ago they ran.", kind, &[]);
        assert!(matches!(&values[0], Value::Fragments(parts) if !parts.is_empty()), "{kind:?}");
        assert!(matches!(&values[1], Value::Metrics(m) if !m.rows.is_empty()), "{kind:?}");
    }
}

#[test]
fn the_intertext_lens_finds_echoes_of_other_posts() {
    let mut spec = AlchemySpec::default();
    let source = spec.add(NodeKind::ConstText, (0, 0));
    set(&mut spec, source, "text", text("I dreamt of the golden key last night."));
    let lens = spec.add(NodeKind::Kristeva, (300, 0));
    spec.link(Pin::new(source, 0), Pin::new(lens, 0)).unwrap();
    set(&mut spec, lens, "phrase", ParamValue::Number(2.0));
    let evaluation = Evaluator::default().evaluate(&spec, &Shelf);
    let Some(NodeState::Ready(values)) = evaluation.state(lens) else { panic!() };
    assert_eq!(values[1], Value::Posts(vec![PostId::from("t1"), PostId::from("x1")]));
    assert!(matches!(&values[0], Value::Fragments(lines) if lines.iter().any(|l| l.contains("golden key"))));
}
