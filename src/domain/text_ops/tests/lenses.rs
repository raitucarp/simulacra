//! The readings: words and sentences, lighting, overlays, camera and material.

use crate::domain::text_ops::lens::camera::{read_camera, Person};
use crate::domain::text_ops::lens::lighting::Lighting;
use crate::domain::text_ops::lens::material::{read_material, Tone};
use crate::domain::text_ops::lens::overlays::Overlay;
use crate::domain::text_ops::lens::MarkKind;
use crate::domain::text_ops::words::{capitalize, decapitalize, match_case, sentences, tidy};

fn marked<'a>(text: &'a str, marks: &[crate::domain::text_ops::lens::Mark], kind: MarkKind) -> Vec<&'a str> {
    marks.iter().filter(|mark| mark.kind == kind).map(|mark| &text[mark.range.clone()]).collect()
}

#[test]
fn sentences_split_at_terminators_and_lines() {
    let text = "One. \"Two!\" Three?\nFour… five";
    let parts: Vec<&str> = sentences(text).into_iter().map(|range| &text[range]).collect();
    assert_eq!(parts, ["One.", "\"Two!\"", "Three?", "Four…", "five"]);
    assert!(sentences("   ").is_empty());
    assert_eq!(sentences("3.5 apples").len(), 1, "a decimal point is no end");
}

#[test]
fn case_helpers() {
    assert_eq!(match_case("Cat", "dog"), "Dog");
    assert_eq!(match_case("CAT", "dog"), "DOG");
    assert_eq!(match_case("cat", "Dog"), "dog");
    assert_eq!(capitalize("élan"), "Élan");
    assert_eq!(decapitalize("The end"), "the end");
    assert_eq!(decapitalize("I know"), "I know");
    assert_eq!(decapitalize("NASA said"), "NASA said");
    assert_eq!(tidy("a  ,b ( c ) d ."), "a,b (c) d.");
}

#[test]
fn stopwords_are_sorted_for_lookup() {
    use crate::domain::text_ops::words::is_stopword;
    assert!(is_stopword("the") && is_stopword("your") && is_stopword("a"));
    assert!(!is_stopword("river"));
}

#[test]
fn foregrounding_lights_rare_words_and_parallel_openings() {
    let text = "We came. We saw. Everything was extraordinary and LOUD.";
    let marks = Lighting::Foregrounding.marks(text);
    assert_eq!(marked(text, &marks, MarkKind::Parallel), ["We", "We"]);
    assert_eq!(marked(text, &marks, MarkKind::Deviation), ["Everything", "extraordinary", "LOUD"]);
}

#[test]
fn figure_is_the_most_salient_sentence() {
    let text = "It was late. The lighthouse keeper watched the lighthouse beam sweep the lighthouse rocks.";
    let marks = Lighting::FigureGround.marks(text);
    assert_eq!(marked(text, &marks, MarkKind::Figure), ["The lighthouse keeper watched the lighthouse beam sweep the lighthouse rocks."]);
    assert_eq!(marked(text, &marks, MarkKind::Ground), ["It was late."]);
}

#[test]
fn salience_is_hottest_on_repeated_long_words() {
    let text = "The lighthouse stood. A lighthouse keeper slept.";
    let marks = Lighting::Salience.marks(text);
    let hottest = marks.iter().max_by_key(|mark| mark.level).unwrap();
    assert_eq!(&text[hottest.range.clone()], "lighthouse");
    assert_eq!(hottest.level, 100);
    assert!(marks.iter().all(|mark| mark.kind == MarkKind::Heat && !["The", "A"].contains(&&text[mark.range.clone()])));
}

#[test]
fn readability_scores_each_sentence() {
    let text = "The cat sat. Incomprehensible institutional responsibilities proliferated unexpectedly. Hi.";
    let marks = Overlay::Readability.marks(text);
    assert_eq!(marks.len(), 2, "a sentence under three words gets no score");
    assert!(marks[0].level > marks[1].level, "{marks:?}");
    assert_eq!(marks[0].level, 100);
}

#[test]
fn rhythm_stresses_content_words() {
    let text = "the extraordinary cat";
    let marks = Overlay::Rhythm.marks(text);
    assert_eq!(marks.iter().map(|mark| mark.level).collect::<Vec<_>>(), [20, 100, 35]);
}

#[test]
fn sound_hears_alliteration_and_assonance() {
    let text = "Big bold bears. Green trees freeze.";
    let marks = Overlay::Sound.marks(text);
    assert_eq!(marked(text, &marks, MarkKind::Alliteration), ["Big", "bold", "bears"]);
    assert_eq!(marked(text, &marks, MarkKind::Assonance), ["Green", "trees", "freeze"]);
}

#[test]
fn repetition_counts_content_words() {
    let text = "Time is time, and the time is now.";
    let marks = Overlay::Repetition.marks(text);
    assert_eq!(marked(text, &marks, MarkKind::Repetition), ["Time", "time", "time"]);
    assert_eq!(marks[0].level, 90);
}

#[test]
fn camera_reads_person_distance_and_zoom() {
    let close = read_camera("I felt the cold now. \"Run,\" she said. I knew.");
    assert_eq!(close.person, Person::First);
    assert!(close.closeness >= 60, "{close:?}");
    assert!(close.zoom > 50);
    let far = read_camera("For years they usually met every spring, and often since.");
    assert_eq!((far.person, far.closeness), (Person::Third, 0));
    assert!(far.zoom < 50);
    assert_eq!(read_camera("Rain.").person, Person::None);
}

#[test]
fn material_reads_diction_texture_and_tone() {
    let plain = read_material("The dog ran. It sat. We had fun.");
    let grand = read_material("Magnificently luminous, the extraordinary cathedral's architectural splendour overwhelmed every attentive visitor.");
    assert!(grand.diction > plain.diction && grand.texture > plain.texture, "{plain:?} {grand:?}");
    assert_eq!(read_material("Thank you, friend, with love.").tone, Tone::Warm);
    assert_eq!(read_material("We must go now!").tone, Tone::Urgent);
    assert_eq!(read_material("").tone, Tone::Neutral);
}
