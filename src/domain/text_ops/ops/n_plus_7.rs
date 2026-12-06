//! N+7 (Oulipo): every noun found in the dictionary is replaced by the noun N entries later.

use super::super::words::{is_word, match_case, tokens};
use super::super::{Family, OpResult, ParamSpec, Params, Text, TextOp};
use super::nouns::NOUNS;

const SHIFT: ParamSpec = ParamSpec::int("shift", 1, 30, 7);
const PARAMS: &[ParamSpec] = &[SHIFT];

/// The N+7 operator.
pub struct NPlusSeven;

/// The noun `shift` entries after `word` (a plural `-s` kept), when `word` is a listed noun.
fn shifted(word: &str, shift: usize) -> Option<String> {
    let lower = word.to_lowercase();
    let (stem, plural) = match NOUNS.binary_search(&lower.as_str()) {
        Ok(_) => (lower.as_str(), false),
        Err(_) => (lower.strip_suffix('s').filter(|stem| NOUNS.binary_search(stem).is_ok())?, true),
    };
    let at = NOUNS.binary_search(&stem).ok()?;
    let next = NOUNS[(at + shift) % NOUNS.len()];
    let next = if plural { format!("{next}s") } else { next.to_string() };
    Some(match_case(word, &next))
}

impl TextOp for NPlusSeven {
    fn key(&self) -> &'static str {
        "n_plus_7"
    }

    fn family(&self) -> Family {
        Family::Constraint
    }

    fn icon(&self) -> &'static str {
        "book-a"
    }

    fn params(&self) -> &'static [ParamSpec] {
        PARAMS
    }

    fn apply(&self, text: &Text, params: &Params) -> OpResult<Text> {
        let shift = params.int(&SHIFT) as usize;
        let out: String = tokens(text.as_str()).into_iter().map(|token| if is_word(token) { shifted(token, shift).unwrap_or_else(|| token.to_string()) } else { token.to_string() }).collect();
        Ok(Text::new(out))
    }
}
