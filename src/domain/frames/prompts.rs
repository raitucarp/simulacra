//! What agents are told when asked to fill a frame in: a brief of the tool, and what each of
//! its places asks for. Agents write in English like every other prompt; the line asks for
//! one short piece so a reply fits its slot.
//!
//! To add a tool's prompts: a `const` [`ToolPrompt`] below, returned from [`tool_prompt`],
//! with one ask per region key of `regions.rs`.

use super::grid_tools;
use super::levels::prompts as levels;
use super::tree::{place_key, FillContext};
use super::place::Place;
use super::tool::ToolKey;

/// Most words a piece should have.
pub const PIECE_WORDS: usize = 25;

/// How agents are told to use one tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolPrompt {
    /// The tool's name, in English.
    pub name: &'static str,
    /// What the tool is for, in one sentence.
    pub brief: &'static str,
    /// What each place asks for, by region key.
    pub asks: &'static [(&'static str, &'static str)],
}

impl ToolPrompt {
    /// What the place with region `key` asks for.
    pub fn ask(&self, key: &str) -> Option<&'static str> {
        self.asks.iter().find(|(region, _)| *region == key).map(|(_, ask)| *ask)
    }
}

const EISENHOWER: ToolPrompt = ToolPrompt {
    name: "Eisenhower matrix",
    brief: "It sorts tasks by whether they are urgent and whether they are important, so the important work gets done first.",
    asks: &[
        ("do", "one task that is both urgent and important, to do today"),
        ("schedule", "one task that is important but not urgent, to put in the calendar"),
        ("delegate", "one task that is urgent but not important, that someone else could do"),
        ("drop", "one task that is neither urgent nor important, that can be dropped"),
    ],
};

/// The prompts of `tool` (`None` for a tool not built yet).
pub fn tool_prompt(tool: ToolKey) -> Option<&'static ToolPrompt> {
    match tool {
        ToolKey::Eisenhower => Some(&EISENHOWER),
        ToolKey::SixHats => Some(&super::views_tools::SIX_HATS),
        ToolKey::DecisionMatrix => Some(&super::views_tools::DECISION_MATRIX),
        ToolKey::ZwickyBox => Some(&super::views_tools::ZWICKY_BOX),
        ToolKey::ConnectionCircles | ToolKey::BalancingLoop | ToolKey::ReinforcingLoop | ToolKey::ConceptMap => super::system_tools::prompt(tool),
        ToolKey::ImpactEffort => Some(&grid_tools::IMPACT_EFFORT_PROMPT),
        ToolKey::HardChoice => Some(&grid_tools::HARD_CHOICE_PROMPT),
        ToolKey::SpeedOrQuality => Some(&grid_tools::SPEED_OR_QUALITY_PROMPT),
        ToolKey::Cynefin => Some(&grid_tools::CYNEFIN_PROMPT),
        ToolKey::LadderOfInference => Some(&levels::LADDER_OF_INFERENCE),
        ToolKey::AbstractionLadder => Some(&levels::ABSTRACTION_LADDER),
        ToolKey::Iceberg => Some(&levels::ICEBERG),
        ToolKey::MintoPyramid => Some(&levels::MINTO_PYRAMID),
        ToolKey::SecondOrder => Some(&levels::SECOND_ORDER),
        ToolKey::ProductiveThinking | ToolKey::Inversion | ToolKey::Sbi | ToolKey::OodaLoop | ToolKey::ConflictResolution => super::steps::tool_prompt(tool),
        _ => super::tree::prompts::tree_prompt(tool),
    }
}

/// The line added to an agent's prompt to fill `place` of a `tool` frame asking `question`
/// (`None` when the tool has no prompts or the place is not one of its own).
pub fn fill_in_line(tool: ToolKey, question: &str, place: &Place) -> Option<String> {
    fill_in_line_with(tool, question, place, &FillContext::default())
}

/// [`fill_in_line`], telling the agent the pieces around the place (`context`): the path
/// above it in a tree, the pieces already there, the step before in a chain. A child's
/// place asks what the tool asks of a child.
pub fn fill_in_line_with(tool: ToolKey, question: &str, place: &Place, context: &FillContext) -> Option<String> {
    let prompt = tool_prompt(tool)?;
    let ask = prompt.ask(place_key(tool, place)?)?;
    let question = question.trim();
    Some(format!(
        "You are helping think through \"{question}\" with the {name}. {brief} Write exactly one short piece for it: {ask}.{around} Reply with that piece only, in one sentence of at most {PIECE_WORDS} words, with no preamble, no list and no hashtags.",
        name = prompt.name,
        brief = prompt.brief,
        around = context.lines(),
    ))
}
