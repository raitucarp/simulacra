//! Point of view: the narrating person moved (I ↔ you ↔ she), with the verb after a subject
//! agreeing ("I am" → "she is", "I walk" → "she walks").

use super::super::words::{capitalize, is_word, tokens};
use super::super::{Family, OpResult, ParamSpec, Params, Text, TextOp};
use super::pov_forms::{agree, form, slot_of, Person, SUBJECT};

const PERSONS: &[&str] = &["first", "second", "third"];
const FROM: ParamSpec = ParamSpec::choice("from", PERSONS, "first");
const TO: ParamSpec = ParamSpec::choice("to", PERSONS, "third");
const PARAMS: &[ParamSpec] = &[FROM, TO];

/// The point-of-view operator.
pub struct PointOfView;

/// The lowercase words of `tokens` by token index.
fn lowered(tokens: &[&str]) -> Vec<Option<String>> {
    tokens.iter().map(|token| is_word(token).then(|| token.to_lowercase())).collect()
}

/// Whether a token ends a sentence (so the next word starts one).
fn ends_sentence(token: &str) -> bool {
    token.contains(['.', '!', '?', '\n'])
}

/// `word` cased for its place: capital at a sentence start and for "I", else lowercase.
fn cased(word: &str, starts: bool) -> String {
    if starts || word == "i" || word.starts_with("i'") {
        capitalize(word)
    } else {
        word.to_string()
    }
}

impl TextOp for PointOfView {
    fn key(&self) -> &'static str {
        "point_of_view"
    }

    fn family(&self) -> Family {
        Family::Grammar
    }

    fn icon(&self) -> &'static str {
        "user-check"
    }

    fn params(&self) -> &'static [ParamSpec] {
        PARAMS
    }

    fn apply(&self, text: &Text, params: &Params) -> OpResult<Text> {
        let (from, to) = (Person::from_key(params.choice(&FROM)), Person::from_key(params.choice(&TO)));
        if from == to {
            return Ok(text.clone());
        }
        let tokens = tokens(text.as_str());
        let words = lowered(&tokens);
        let word_at = |index: usize, step: isize| -> Option<&str> {
            let mut at = index as isize + step;
            while at >= 0 && (at as usize) < words.len() {
                if let Some(word) = &words[at as usize] {
                    return Some(word.as_str());
                }
                at += step;
            }
            None
        };
        let (mut out, mut starts, mut agreeing) = (String::new(), true, false);
        for (index, token) in tokens.iter().enumerate() {
            let Some(lower) = &words[index] else {
                starts |= ends_sentence(token);
                out.push_str(token);
                continue;
            };
            let slot = slot_of(from, lower, word_at(index, -1), word_at(index, 1));
            let replaced = match slot {
                Some(slot) => Some(cased(form(to, slot), starts)),
                None if agreeing => agree(lower, from, to).map(|verb| cased(&verb, starts)),
                None => None,
            };
            agreeing = slot == Some(SUBJECT);
            out.push_str(replaced.as_deref().unwrap_or(token));
            starts = false;
        }
        Ok(Text::new(out))
    }
}
