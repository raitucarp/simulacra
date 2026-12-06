//! Condense: wordy phrases shortened, then (by strength) intensifiers and hedges dropped.

use super::super::words::{capitalize, tidy};
use super::super::{Family, OpError, OpResult, ParamSpec, Params, Text, TextOp};

const STRENGTH: ParamSpec = ParamSpec::int("strength", 1, 3, 2);
const PARAMS: &[ParamSpec] = &[STRENGTH];

/// Wordy phrases and their short forms (strength 1 and up).
const PHRASES: &[(&str, &str)] = &[
    ("due to the fact that", "because"),
    ("in spite of the fact that", "although"),
    ("at this point in time", "now"),
    ("in the event that", "if"),
    ("for the purpose of", "for"),
    ("with regard to", "about"),
    ("in order to", "to"),
    ("a large number of", "many"),
    ("the majority of", "most"),
    ("is able to", "can"),
    ("are able to", "can"),
    ("at the present time", "now"),
    ("in close proximity to", "near"),
];
/// Intensifiers that rarely add anything (strength 2 and up).
const INTENSIFIERS: &[&str] = &["actually", "basically", "completely", "definitely", "extremely", "literally", "quite", "rather", "really", "simply", "totally", "truly", "very"];
/// Hedges (strength 3).
const HEDGES: &[&str] = &["kind of", "sort of", "i think", "i guess", "maybe", "perhaps", "somewhat", "arguably", "probably", "just"];

/// The condense operator.
pub struct Condense;

/// `text` with every whole-word, case-insensitive `from` replaced by `to` (a capital kept).
fn replace_phrase(text: &str, from: &str, to: &str) -> String {
    let lower = text.to_lowercase();
    if lower.len() != text.len() {
        return text.to_string(); // a letter whose lowercase is longer: offsets would not line up
    }
    let mut out = String::new();
    let mut rest = 0;
    let mut search = 0;
    while let Some(found) = lower[search..].find(from).map(|at| at + search) {
        let end = found + from.len();
        let before = lower[..found].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        let after = lower[end..].chars().next().is_none_or(|c| !c.is_alphanumeric());
        search = end;
        if !(before && after) {
            continue;
        }
        out.push_str(&text[rest..found]);
        let capital = text[found..].chars().next().is_some_and(char::is_uppercase);
        out.push_str(&if capital { capitalize(to) } else { to.to_string() });
        rest = end;
    }
    out.push_str(&text[rest..]);
    out
}

impl TextOp for Condense {
    fn key(&self) -> &'static str {
        "condense"
    }

    fn family(&self) -> Family {
        Family::Shape
    }

    fn icon(&self) -> &'static str {
        "minimize-2"
    }

    fn params(&self) -> &'static [ParamSpec] {
        PARAMS
    }

    fn apply(&self, text: &Text, params: &Params) -> OpResult<Text> {
        let strength = params.int(&STRENGTH);
        let mut out = PHRASES.iter().fold(text.as_str().to_string(), |acc, (from, to)| replace_phrase(&acc, from, to));
        let mut drops: Vec<&str> = Vec::new();
        if strength >= 2 {
            drops.extend(INTENSIFIERS);
        }
        if strength >= 3 {
            drops.extend(HEDGES);
        }
        out = drops.iter().fold(out, |acc, word| replace_phrase(&acc, word, ""));
        let out = tidy(&out);
        let out = out.lines().map(|line| capitalize(line)).collect::<Vec<_>>().join("\n");
        if !out.chars().any(char::is_alphanumeric) {
            return Err(OpError::Empty);
        }
        Ok(Text::new(out))
    }
}
