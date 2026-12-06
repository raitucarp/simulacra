//! Golden tests: each deterministic operator on fixed texts, against its expected output.

use super::{choice, int, ok, run};
use crate::domain::text_ops::OpError;

#[test]
fn condense_shortens_wordy_phrases_first() {
    let text = "Due to the fact that it rained, we stayed in order to rest.";
    assert_eq!(ok("condense", text, &[("strength", int(1))]), "Because it rained, we stayed to rest.");
}

#[test]
fn condense_drops_intensifiers_then_hedges() {
    assert_eq!(ok("condense", "It was really very good.", &[]), "It was good.");
    assert_eq!(ok("condense", "I think it is perhaps just fine.", &[("strength", int(3))]), "It is fine.");
    assert_eq!(ok("condense", "I think it is perhaps just fine.", &[("strength", int(1))]), "I think it is perhaps just fine.");
}

#[test]
fn condense_never_leaves_nothing() {
    assert_eq!(run("condense", "Very.", &[]), Err(OpError::Empty));
}

#[test]
fn point_of_view_moves_first_to_third_with_agreement() {
    let text = "I am tired, so I walk home with my dog.";
    assert_eq!(ok("point_of_view", text, &[]), "She is tired, so she walks home with her dog.");
}

#[test]
fn point_of_view_moves_first_to_second() {
    let text = "I told myself that I was right.";
    assert_eq!(ok("point_of_view", text, &[("to", choice("second"))]), "You told yourself that you were right.");
}

#[test]
fn point_of_view_moves_third_to_first() {
    let text = "She says her plan works.";
    assert_eq!(ok("point_of_view", text, &[("from", choice("third")), ("to", choice("first"))]), "I say my plan works.");
}

#[test]
fn point_of_view_reads_you_as_object_after_a_verb() {
    let text = "You know I saw you.";
    assert_eq!(ok("point_of_view", text, &[("from", choice("second")), ("to", choice("third"))]), "She knows I saw her.");
}

#[test]
fn point_of_view_to_the_same_person_changes_nothing() {
    let text = "I walk.";
    assert_eq!(ok("point_of_view", text, &[("to", choice("first"))]), text);
}

#[test]
fn lipogram_drops_words_with_the_letter() {
    assert_eq!(ok("lipogram", "The cat sat on the mat.", &[]), "Cat sat on mat.");
    assert_eq!(ok("lipogram", "A cat and a dog.", &[("letter", choice("a"))]), "Dog.");
    assert_eq!(run("lipogram", "eerie trees", &[]), Err(OpError::Empty));
}

#[test]
fn n_plus_7_shifts_listed_nouns() {
    assert_eq!(ok("n_plus_7", "The cat sat in the garden.", &[]), "The coffee sat in the hair.");
}

#[test]
fn n_plus_7_keeps_plurals_and_capitals() {
    assert_eq!(ok("n_plus_7", "Dogs and Cats.", &[]), "Eyes and Coffees.");
    assert_eq!(ok("n_plus_7", "A year.", &[("shift", int(1))]), "A apple.");
}

#[test]
fn n_plus_7_leaves_unknown_words() {
    assert_eq!(ok("n_plus_7", "Nothing listed here, truly.", &[]), "Nothing listed here, truly.");
}

#[test]
fn snowball_grows_a_letter_a_line() {
    assert_eq!(ok("snowball", "I am the only poet and dreamer here tonight.", &[]), "i\nam\nthe\nonly");
    assert_eq!(ok("snowball", "We all walk under heavy rains.", &[("start", int(2))]), "we\nall\nwalk\nunder");
    assert_eq!(run("snowball", "a an the", &[("start", int(6))]), Err(OpError::Empty));
}

#[test]
fn rhythm_splits_a_long_sentence_at_and() {
    let text = "We walked to the old harbour at dawn, and the boats were already gone from the water.";
    assert_eq!(ok("rhythm", text, &[("longest", int(8))]), "We walked to the old harbour at dawn. The boats were already gone from the water.");
}

#[test]
fn rhythm_keeps_but_when_it_splits() {
    let text = "The plan was simple and clear, but nobody wanted to follow it.";
    assert_eq!(ok("rhythm", text, &[("longest", int(8))]), "The plan was simple and clear. But nobody wanted to follow it.");
}

#[test]
fn rhythm_joins_fragments_to_the_sentence_before() {
    assert_eq!(ok("rhythm", "I ran. Fast. Then I stopped to breathe.", &[]), "I ran, fast. Then I stopped to breathe.");
}

#[test]
fn rhythm_keeps_paragraphs() {
    assert_eq!(ok("rhythm", "One two three.\nFour five six.", &[]), "One two three.\nFour five six.");
}
