//! Rhythm smoothing: sentences longer than the limit are split at a conjunction or semicolon
//! near their middle; fragments shorter than the floor join the sentence before them.

use super::super::words::{capitalize, decapitalize, sentences};
use super::super::{Family, OpResult, ParamSpec, Params, Text, TextOp};

const LONGEST: ParamSpec = ParamSpec::int("longest", 8, 40, 22);
const SHORTEST: ParamSpec = ParamSpec::int("shortest", 1, 8, 3);
const PARAMS: &[ParamSpec] = &[LONGEST, SHORTEST];
/// Where a long sentence may break, and whether the joining word starts the new sentence.
const BREAKS: [(&str, bool); 4] = [(", and ", false), (", but ", true), (", so ", true), ("; ", true)];
const TERMINATORS: [char; 4] = ['.', '!', '?', '…'];

/// The rhythm operator.
pub struct Rhythm;

fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// `sentence` split once at the break nearest its middle, if it has one.
fn split_once(sentence: &str) -> Option<(String, String)> {
    let middle = sentence.len() / 2;
    let (at, pattern, keep) = BREAKS.iter().flat_map(|(pattern, keep)| sentence.match_indices(pattern).map(move |(at, _)| (at, *pattern, *keep))).min_by_key(|(at, _, _)| at.abs_diff(middle))?;
    let head = format!("{}.", sentence[..at].trim_end_matches(','));
    let tail_start = if keep { at + pattern.find(|c: char| c.is_alphabetic()).unwrap_or(pattern.len()) } else { at + pattern.len() };
    let tail = capitalize(sentence[tail_start..].trim_start());
    (word_count(&head) > 1 && word_count(&tail) > 1).then_some((head, tail))
}

/// `sentence` split until every part is within `longest` words (or cannot be split).
fn split_long(sentence: &str, longest: usize, out: &mut Vec<String>) {
    match (word_count(sentence) > longest).then(|| split_once(sentence)).flatten() {
        Some((head, tail)) => {
            split_long(&head, longest, out);
            split_long(&tail, longest, out);
        }
        None => out.push(sentence.to_string()),
    }
}

/// `parts` with every sentence under `shortest` words joined to the one before it.
fn merge_short(parts: Vec<String>, shortest: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in parts {
        match out.last_mut() {
            Some(previous) if word_count(&part) < shortest => {
                let open = previous.trim_end_matches(TERMINATORS).to_string();
                *previous = format!("{open}, {}", decapitalize(&part));
            }
            _ => out.push(part),
        }
    }
    out
}

impl TextOp for Rhythm {
    fn key(&self) -> &'static str {
        "rhythm"
    }

    fn family(&self) -> Family {
        Family::Shape
    }

    fn icon(&self) -> &'static str {
        "activity"
    }

    fn params(&self) -> &'static [ParamSpec] {
        PARAMS
    }

    fn apply(&self, text: &Text, params: &Params) -> OpResult<Text> {
        let (longest, shortest) = (params.int(&LONGEST) as usize, params.int(&SHORTEST) as usize);
        let paragraphs: Vec<String> = text
            .as_str()
            .split('\n')
            .map(|paragraph| {
                let mut parts = Vec::new();
                for range in sentences(paragraph) {
                    split_long(&paragraph[range], longest, &mut parts);
                }
                merge_short(parts, shortest).join(" ")
            })
            .collect();
        Ok(Text::new(paragraphs.join("\n")))
    }
}
