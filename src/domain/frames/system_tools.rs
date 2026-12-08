//! The system-map tools' places and prompts: connection circles, the balancing and the
//! reinforcing feedback loop, and the concept map. Each board has one place that grows (a
//! [`Place::Node`] per piece); what joins the pieces is in [`super::links`].
//! `regions.rs` and `prompts.rs` hand these tools here, one arm each.

use super::place::{Place, Region};
use super::prompts::ToolPrompt;
use super::tool::ToolKey;

/// Connection circles: one ring of elements; the links are drawn between them.
static CONNECTION_CIRCLES: [Region; 1] = [Region::new(Place::Node, "element")];
/// The feedback loops: the variables round the loop.
static BALANCING_LOOP: [Region; 1] = [Region::new(Place::Node, "variable")];
static REINFORCING_LOOP: [Region; 1] = [Region::new(Place::Node, "variable")];
/// Concept map: concepts anywhere on the map.
static CONCEPT_MAP: [Region; 1] = [Region::new(Place::Node, "concept")];

/// The places of a system-map `tool` (none for any other tool).
pub fn regions(tool: ToolKey) -> &'static [Region] {
    match tool {
        ToolKey::ConnectionCircles => &CONNECTION_CIRCLES,
        ToolKey::BalancingLoop => &BALANCING_LOOP,
        ToolKey::ReinforcingLoop => &REINFORCING_LOOP,
        ToolKey::ConceptMap => &CONCEPT_MAP,
        _ => &[],
    }
}

const CONNECTION_CIRCLES_PROMPT: ToolPrompt = ToolPrompt {
    name: "connection circles",
    brief: "It places the elements of a system round a circle and draws arrows from causes to effects, marked + when both move the same way and - when they move opposite ways, to find the loops that drive the system.",
    asks: &[("element", "one element of the system that can rise or fall over time, named as a quantity, such as \"team morale\" or \"orders per week\"")],
};

const BALANCING_LOOP_PROMPT: ToolPrompt = ToolPrompt {
    name: "balancing feedback loop",
    brief: "It traces a loop of causes that pushes a system back toward a goal: an odd number of its links work the opposite way (-).",
    asks: &[("variable", "one variable of the loop, named as a quantity that can rise or fall, such as \"the gap to the goal\" or \"corrective action\"")],
};

const REINFORCING_LOOP_PROMPT: ToolPrompt = ToolPrompt {
    name: "reinforcing feedback loop",
    brief: "It traces a loop of causes that feeds on itself, so change grows faster and faster (a virtuous or vicious circle): its links all work the same way, or an even number work the opposite way.",
    asks: &[("variable", "one variable of the loop, named as a quantity that can rise or fall, such as \"word of mouth\" or \"new customers\"")],
};

const CONCEPT_MAP_PROMPT: ToolPrompt = ToolPrompt {
    name: "concept map",
    brief: "It links the concepts of a topic with labelled arrows (leads to, is part of, causes) to show how the ideas fit together.",
    asks: &[("concept", "one key concept of the topic, in a few words")],
};

/// The prompts of a system-map `tool` (`None` for any other tool).
pub fn prompt(tool: ToolKey) -> Option<&'static ToolPrompt> {
    match tool {
        ToolKey::ConnectionCircles => Some(&CONNECTION_CIRCLES_PROMPT),
        ToolKey::BalancingLoop => Some(&BALANCING_LOOP_PROMPT),
        ToolKey::ReinforcingLoop => Some(&REINFORCING_LOOP_PROMPT),
        ToolKey::ConceptMap => Some(&CONCEPT_MAP_PROMPT),
        _ => None,
    }
}
