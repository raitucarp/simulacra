//! The places and prompts of the views-and-tables tools (six hats, decision matrix, Zwicky box),
//! and the context a table cell's ask needs: which option and criterion a score is for, which
//! part a value belongs to, and what is already listed so agents add something new.

use super::place::{Place, Region};
use super::prompts::ToolPrompt;
use super::tool::ToolKey;

/// Six thinking hats: one lane per hat, in the order they are usually worn.
pub(super) static SIX_HATS_PLACES: [Region; 6] = [
    Region::new(Place::Lane(0), "white"),
    Region::new(Place::Lane(1), "red"),
    Region::new(Place::Lane(2), "black"),
    Region::new(Place::Lane(3), "yellow"),
    Region::new(Place::Lane(4), "green"),
    Region::new(Place::Lane(5), "blue"),
];

/// Decision matrix: options down the first column, criteria across the first row, scores
/// where they meet.
pub(super) static DECISION_MATRIX_PLACES: [Region; 3] = [
    Region::new(Place::Cell { row: 1, col: 0 }, "option"),
    Region::new(Place::Cell { row: 0, col: 1 }, "criterion"),
    Region::new(Place::Cell { row: 1, col: 1 }, "score"),
];

/// Zwicky box: the parts of the problem across the first row, their values under them.
pub(super) static ZWICKY_BOX_PLACES: [Region; 2] = [Region::new(Place::Cell { row: 0, col: 1 }, "parameter"), Region::new(Place::Cell { row: 1, col: 1 }, "value")];

pub(super) const SIX_HATS: ToolPrompt = ToolPrompt {
    name: "Six Thinking Hats",
    brief: "It looks at a question one way at a time, each hat a different role, so facts, feelings, risks, benefits, new ideas and the process each get their own turn.",
    asks: &[
        ("white", "wearing the white hat: one fact or piece of information that matters here, or one thing still to find out, with no opinion or judgement"),
        ("red", "wearing the red hat: one gut feeling or emotional reaction to it, said plainly, with no reasons given"),
        ("black", "wearing the black hat: one risk, weakness or reason it could go wrong, said with care"),
        ("yellow", "wearing the yellow hat: one benefit or reason it could work, said with optimism"),
        ("green", "wearing the green hat: one new idea, alternative or creative twist, without judging it"),
        ("blue", "wearing the blue hat, the one steering the thinking: one next step for the process or one thing to decide next"),
    ],
};

pub(super) const DECISION_MATRIX: ToolPrompt = ToolPrompt {
    name: "decision matrix",
    brief: "It scores each option against criteria weighted by how much they matter, so the option with the best total stands out.",
    asks: &[
        ("option", "one option to choose between, in a few words, unlike the options already listed"),
        ("criterion", "one criterion that matters in this choice, in a few words, unlike the criteria already listed"),
        ("score", "a score from 1 (poor) to 5 (excellent) for how well the option meets the criterion, written as the number, a dash and a one-line reason, like \"4 — it fits the budget\""),
    ],
};

pub(super) const ZWICKY_BOX: ToolPrompt = ToolPrompt {
    name: "Zwicky box (morphological analysis)",
    brief: "It breaks a problem into the parts that can vary, lists values for each part, then combines one value per part into new ideas.",
    asks: &[
        ("parameter", "one part or dimension of the problem that can vary, in a few words, unlike the parts already listed"),
        ("value", "one value this part could take, in a few words, unlike the values already listed for it"),
    ],
};

/// The texts at `place` among `pieces`, quoted and joined.
fn quoted(pieces: &[(&Place, &str)], at: impl Fn(&Place) -> bool) -> Option<String> {
    let texts: Vec<String> = pieces.iter().filter(|(place, _)| at(place)).map(|(_, text)| format!("\"{}\"", text.trim())).collect();
    (!texts.is_empty()).then(|| texts.join("; "))
}

fn head(pieces: &[(&Place, &str)], row: u8, col: u8) -> Option<String> {
    pieces.iter().find(|(place, _)| **place == Place::Cell { row, col }).map(|(_, text)| text.trim().to_string())
}

/// What an agent filling `place` of a `tool` frame needs to know of its `pieces` (place and
/// text), as sentences; empty when the place needs nothing more.
pub fn context_line(tool: ToolKey, place: &Place, pieces: &[(&Place, &str)]) -> String {
    let Place::Cell { row, col } = *place else { return String::new() };
    let listed = |label: &str, at: &dyn Fn(&Place) -> bool| quoted(pieces, at).map(|list| format!("{label} already listed: {list}."));
    let line = match (tool, row, col) {
        (ToolKey::DecisionMatrix, _, 0) => listed("Options", &|place| matches!(place, Place::Cell { row: 1.., col: 0 })),
        (ToolKey::DecisionMatrix, 0, _) | (ToolKey::ZwickyBox, 0, _) => {
            let label = if tool == ToolKey::ZwickyBox { "Parts" } else { "Criteria" };
            listed(label, &|place| matches!(place, Place::Cell { row: 0, col: 1.. }))
        }
        (ToolKey::DecisionMatrix, _, _) => Some(format!("The option is \"{}\". The criterion is \"{}\".", head(pieces, row, 0).unwrap_or_default(), head(pieces, 0, col).unwrap_or_default())),
        (ToolKey::ZwickyBox, _, _) => {
            let values = listed("Values", &|place| matches!(place, Place::Cell { row: 1.., col: at } if *at == col)).map(|line| format!(" {line}")).unwrap_or_default();
            Some(format!("The part is \"{}\".{values}", head(pieces, 0, col).unwrap_or_default()))
        }
        _ => None,
    };
    line.unwrap_or_default()
}
