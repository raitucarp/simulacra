//! What agents are told about each levels tool: a brief that names the order its levels are
//! worked in, and one ask per level (keyed like `places.rs`).

use crate::domain::frames::prompts::ToolPrompt;

pub(in crate::domain::frames) const LADDER_OF_INFERENCE: ToolPrompt = ToolPrompt {
    name: "Ladder of inference",
    brief: "It traces a conclusion back down, one rung at a time, from the actions it drives to the observable facts it started from, so leaps in reasoning show.",
    asks: &[
        ("actions", "one action taken, or about to be taken, because of this way of seeing things"),
        ("beliefs", "one belief about the world that those actions rest on"),
        ("conclusions", "one conclusion drawn here that leads to that belief"),
        ("assumptions", "one assumption, often unspoken, that the conclusion depends on"),
        ("meanings", "one meaning added to the selected facts, such as a story about why they happened"),
        ("selected", "one fact picked out and noticed over everything else that was there"),
        ("data", "one plain, observable fact a camera would have recorded, with no interpretation"),
    ],
};

pub(in crate::domain::frames) const ABSTRACTION_LADDER: ToolPrompt = ToolPrompt {
    name: "Abstraction ladder",
    brief: "It restates a problem at different heights, one rung at a time: asking why climbs to the purpose behind it, asking how climbs down to concrete actions.",
    asks: &[
        ("purpose", "the deeper purpose behind that reason, asking why once more"),
        ("why", "why the problem matters: the goal one rung above the problem as stated"),
        ("problem", "the problem restated plainly as a question that starts with \"How might we\""),
        ("how", "one way the problem could be tackled, one rung below it"),
        ("act", "one concrete action, small enough to start now, that carries out that approach"),
    ],
};

pub(in crate::domain::frames) const ICEBERG: ToolPrompt = ToolPrompt {
    name: "Iceberg model",
    brief: "It looks beneath a visible event, one level at a time, for the patterns, structures and mental models that keep producing it.",
    asks: &[
        ("events", "one event that has happened: what can be seen right now"),
        ("patterns", "one pattern or trend over time that this kind of event is part of"),
        ("structures", "one structure behind that pattern: a rule, incentive, process or relationship that produces it"),
        ("models", "one mental model, belief or value that keeps that structure in place"),
    ],
};

pub(in crate::domain::frames) const MINTO_PYRAMID: ToolPrompt = ToolPrompt {
    name: "Minto pyramid",
    brief: "It builds a message from the top down: the answer first, then the few arguments that support it, then the evidence under them.",
    asks: &[
        ("answer", "the main answer or recommendation, stated up front"),
        ("arguments", "one key argument that supports the answer"),
        ("evidence", "one fact, figure or example that backs up one of the arguments"),
    ],
};

pub(in crate::domain::frames) const SECOND_ORDER: ToolPrompt = ToolPrompt {
    name: "Second-order thinking",
    brief: "It follows a decision past its immediate effects: first what happens at once, then what that leads to, and then what that leads to in turn.",
    asks: &[
        ("first", "one immediate consequence of the decision: what happens right away"),
        ("second", "one consequence of a first-order effect, answering \"and then what?\""),
        ("third", "one longer-term consequence that follows from a second-order effect, months or years later"),
    ],
};
