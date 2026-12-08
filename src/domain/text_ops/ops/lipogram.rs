//! Lipogram (Oulipo): every word holding the forbidden letter is left out.

use super::super::words::{capitalize, is_word, tidy, tokens};
use super::super::{Family, OpError, OpResult, ParamSpec, Params, Text, TextOp};

const LETTER: ParamSpec = ParamSpec::choice("letter", &["e", "a", "i", "o", "u", "s", "t"], "e");
const PARAMS: &[ParamSpec] = &[LETTER];

/// The lipogram operator.
pub struct Lipogram;

impl TextOp for Lipogram {
    fn key(&self) -> &'static str {
        "lipogram"
    }

    fn family(&self) -> Family {
        Family::Constraint
    }

    fn icon(&self) -> &'static str {
        "circle-x"
    }

    fn params(&self) -> &'static [ParamSpec] {
        PARAMS
    }

    fn apply(&self, text: &Text, params: &Params) -> OpResult<Text> {
        let letter = params.choice(&LETTER);
        let lines: Vec<String> = text
            .as_str()
            .lines()
            .map(|line| {
                let kept: String = tokens(line).into_iter().filter(|token| !(is_word(token) && token.to_lowercase().contains(letter))).collect();
                capitalize(&tidy(&kept))
            })
            .collect();
        let out = lines.join("\n").trim().to_string();
        if !out.chars().any(char::is_alphanumeric) {
            return Err(OpError::Empty);
        }
        Ok(Text::new(out))
    }
}
