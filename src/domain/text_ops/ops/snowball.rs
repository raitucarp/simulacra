//! Snowball (Oulipo): a line per word, each word one letter longer than the last, picked from
//! the text in reading order.

use super::super::words::{is_word, tokens};
use super::super::{Family, OpError, OpResult, ParamSpec, Params, Text, TextOp};

const START: ParamSpec = ParamSpec::int("start", 1, 6, 1);
const PARAMS: &[ParamSpec] = &[START];

/// The snowball operator.
pub struct Snowball;

impl TextOp for Snowball {
    fn key(&self) -> &'static str {
        "snowball"
    }

    fn family(&self) -> Family {
        Family::Constraint
    }

    fn icon(&self) -> &'static str {
        "chart-column"
    }

    fn params(&self) -> &'static [ParamSpec] {
        PARAMS
    }

    fn apply(&self, text: &Text, params: &Params) -> OpResult<Text> {
        let words: Vec<&str> = tokens(text.as_str()).into_iter().filter(|token| is_word(token)).collect();
        let mut want = params.int(&START) as usize;
        let mut lines = Vec::new();
        let mut from = 0;
        while let Some(found) = words[from.min(words.len())..].iter().position(|word| word.chars().count() == want) {
            let at = from + found;
            lines.push(words[at].to_lowercase());
            from = at + 1;
            want += 1;
        }
        if lines.is_empty() {
            return Err(OpError::Empty);
        }
        Ok(Text::new(lines.join("\n")))
    }
}
