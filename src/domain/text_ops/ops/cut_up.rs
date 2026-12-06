//! Cut-up (Burroughs): the text cut into fragments of a few words and shuffled by a seed.

use super::super::words::capitalize;
use super::super::{Family, OpError, OpResult, ParamSpec, Params, Text, TextOp};
use super::rng::SplitMix;

const SEED: ParamSpec = ParamSpec::int("seed", 0, 9999, 1);
const SIZE: ParamSpec = ParamSpec::int("fragment", 1, 8, 3);
const PARAMS: &[ParamSpec] = &[SEED, SIZE];

/// The cut-up operator.
pub struct CutUp;

impl TextOp for CutUp {
    fn key(&self) -> &'static str {
        "cut_up"
    }

    fn family(&self) -> Family {
        Family::Chance
    }

    fn icon(&self) -> &'static str {
        "shuffle"
    }

    fn params(&self) -> &'static [ParamSpec] {
        PARAMS
    }

    fn apply(&self, text: &Text, params: &Params) -> OpResult<Text> {
        let words: Vec<&str> = text.as_str().split_whitespace().collect();
        if words.is_empty() {
            return Err(OpError::Empty);
        }
        let size = params.int(&SIZE) as usize;
        let mut fragments: Vec<String> = words.chunks(size).map(|chunk| chunk.join(" ")).collect();
        SplitMix::new(params.int(&SEED) as u64).shuffle(&mut fragments);
        Ok(Text::new(capitalize(&fragments.join(" "))))
    }
}
