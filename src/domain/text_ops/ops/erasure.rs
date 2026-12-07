//! Erasure and blackout: most words struck out, a seeded few kept, the poem left in place.

use super::super::hash::fnv1a;
use super::super::{Family, OpError, OpResult, ParamSpec, Params, Text, TextOp};

const KEEP: ParamSpec = ParamSpec::int("keep", 5, 95, 30);
const SEED: ParamSpec = ParamSpec::int("seed", 0, 9999, 1);
const STYLE: ParamSpec = ParamSpec::choice("style", &["blackout", "erasure"], "blackout");
const PARAMS: &[ParamSpec] = &[KEEP, SEED, STYLE];
/// What a blacked-out letter becomes.
const BAR: char = '█';

/// The erasure operator.
pub struct Erasure;

/// Whether word `index` survives at `keep` percent for `seed`.
fn kept(seed: i64, index: usize, keep: i64) -> bool {
    let roll = fnv1a(format!("{seed}:{index}").as_bytes()) % 100;
    (roll as i64) < keep
}

/// `token` struck out: its letters and digits become bars (or spaces), its marks stay.
fn strike(token: &str, blackout: bool) -> String {
    let fill = if blackout { BAR } else { ' ' };
    token.chars().map(|c| if c.is_alphanumeric() { fill } else { c }).collect()
}

impl TextOp for Erasure {
    fn key(&self) -> &'static str {
        "erasure"
    }

    fn family(&self) -> Family {
        Family::Chance
    }

    fn icon(&self) -> &'static str {
        "eraser"
    }

    fn params(&self) -> &'static [ParamSpec] {
        PARAMS
    }

    fn apply(&self, text: &Text, params: &Params) -> OpResult<Text> {
        let (seed, keep, blackout) = (params.int(&SEED), params.int(&KEEP), params.choice(&STYLE) == "blackout");
        let is_word = |token: &str| token.chars().any(char::is_alphanumeric);
        let count = text.as_str().lines().flat_map(|line| line.split(' ')).filter(|token| is_word(token)).count();
        if count == 0 {
            return Err(OpError::Empty);
        }
        let mut keeps: Vec<bool> = (0..count).map(|index| kept(seed, index, keep)).collect();
        if !keeps.contains(&true) {
            keeps[0] = true; // never all gone: the first word stays
        }
        let mut index = 0;
        let mut token_out = |token: &str| {
            if !is_word(token) {
                return token.to_string();
            }
            index += 1;
            if keeps[index - 1] { token.to_string() } else { strike(token, blackout) }
        };
        let lines: Vec<String> = text.as_str().lines().map(|line| line.split(' ').map(&mut token_out).collect::<Vec<_>>().join(" ")).collect();
        Ok(Text::new(lines.join("\n")))
    }
}
