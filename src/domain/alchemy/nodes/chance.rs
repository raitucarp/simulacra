//! Chance: shuffling, sampling, the poet's dice (words drawn from a bag, after Tzara's recipe
//! for a Dadaist poem), and a Markov chain trained on the input. Every draw follows the seed.

use super::super::kind::NodeKind;
use super::super::text::raw_words;
use super::super::value::Value;
use super::rng::Rng;
use super::Args;
use std::collections::HashMap;

pub(super) fn run(args: &Args) -> Value {
    let node = args.node;
    let mut rng = Rng::new(args.seed(1));
    match node.kind {
        NodeKind::Shuffle => {
            let mut parts = args.fragments(0);
            rng.shuffle(&mut parts);
            Value::Fragments(parts)
        }
        NodeKind::Sample => Value::Fragments(sample(args.fragments(0), node.count("count"), &mut rng)),
        NodeKind::Dice => Value::Fragments(dice(&args.text(0), node.count("per_line"), &mut rng)),
        _ => Value::Text(markov(&args.text(0), node.count("order"), node.count("length"), &mut rng)),
    }
}

/// `count` fragments drawn without putting back, in the order they were drawn.
pub fn sample(mut parts: Vec<String>, count: usize, rng: &mut Rng) -> Vec<String> {
    rng.shuffle(&mut parts);
    parts.truncate(count);
    parts
}

/// The words of `text` cut apart, shaken in a bag, and copied out `per_line` to a line.
pub fn dice(text: &str, per_line: usize, rng: &mut Rng) -> Vec<String> {
    let mut words = raw_words(text);
    rng.shuffle(&mut words);
    words.chunks(per_line.max(1)).map(|line| line.join(" ")).collect()
}

/// A walk of up to `length` words through the word chain of `text`, each step chosen from
/// the words that followed the last `order` words there.
pub fn markov(text: &str, order: usize, length: usize, rng: &mut Rng) -> String {
    let words = raw_words(text);
    let order = order.max(1);
    if words.len() <= order {
        return words.join(" ");
    }
    let mut chain: HashMap<&[String], Vec<&String>> = HashMap::new();
    for window in words.windows(order + 1) {
        chain.entry(&window[..order]).or_default().push(&window[order]);
    }
    let start = rng.below(words.len() - order);
    let mut out: Vec<String> = words[start..start + order].to_vec();
    while out.len() < length {
        let state = &out[out.len() - order..];
        let Some(next) = chain.get(state).filter(|options| !options.is_empty()) else { break };
        out.push(next[rng.below(next.len())].clone());
    }
    out.join(" ")
}
