//! The chance operators: the same seed gives the same text (golden), another seed another,
//! and nothing is invented or lost.

use super::{choice, int, ok, run};
use crate::domain::text_ops::OpError;

const TEXT: &str = "The river carried the boat past the mill and under the stone bridge at dusk while the town slept.";

fn sorted_words(text: &str) -> Vec<String> {
    let mut words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    words.sort();
    words
}

#[test]
fn cut_up_is_golden_for_a_seed() {
    assert_eq!(ok("cut_up", TEXT, &[]), CUT_UP_GOLDEN);
    assert_eq!(ok("cut_up", TEXT, &[("seed", int(42)), ("fragment", int(2))]), CUT_UP_GOLDEN_42);
}

#[test]
fn cut_up_keeps_every_word_and_moves_them_by_seed() {
    let one = ok("cut_up", TEXT, &[("seed", int(1))]);
    let two = ok("cut_up", TEXT, &[("seed", int(2))]);
    assert_ne!(one, two);
    assert_eq!(sorted_words(&one), sorted_words(TEXT));
    assert_eq!(run("cut_up", "   ", &[]), Err(OpError::Empty));
}

#[test]
fn erasure_is_golden_for_a_seed() {
    assert_eq!(ok("erasure", TEXT, &[]), ERASURE_GOLDEN);
    assert_eq!(ok("erasure", "Keep this line\nand that one", &[("keep", int(50)), ("style", choice("erasure"))]), ERASURE_GOLDEN_SPACES);
}

#[test]
fn erasure_keeps_the_shape_and_a_share_of_words() {
    let out = ok("erasure", TEXT, &[("keep", int(40))]);
    assert_eq!(out.chars().count(), TEXT.chars().count(), "every letter stays in place");
    let kept = out.split_whitespace().filter(|word| !word.contains('█')).count();
    let total = TEXT.split_whitespace().count();
    assert!(kept > 0 && kept < total, "kept {kept} of {total}");
}

#[test]
fn erasure_never_erases_everything() {
    let out = ok("erasure", "one two", &[("keep", int(5)), ("seed", int(3))]);
    assert!(out.split_whitespace().any(|word| !word.contains('█')), "{out}");
}

const CUT_UP_GOLDEN: &str = "";
const CUT_UP_GOLDEN_42: &str = "";
const ERASURE_GOLDEN: &str = "";
const ERASURE_GOLDEN_SPACES: &str = "";
