//! The grid family beyond Eisenhower: impact–effort, the hard choice model, speed or quality
//! and Cynefin. Each keeps its places (read by `regions.rs`) and its prompts (read by
//! `prompts.rs`) here, so the shared files only route to them.

use super::place::{Place, Quadrant, Region};
use super::prompts::ToolPrompt;

const fn at(quadrant: Quadrant, key: &'static str) -> Region {
    Region::new(Place::Quadrant(quadrant), key)
}

/// Impact–effort: low effort on the left, high impact on top.
pub(super) static IMPACT_EFFORT: [Region; 4] = [
    at(Quadrant::TopLeft, "quick_wins"),
    at(Quadrant::TopRight, "big_bets"),
    at(Quadrant::BottomLeft, "fill_ins"),
    at(Quadrant::BottomRight, "money_pits"),
];

/// Hard choice: options easy to compare on the left, a choice that matters on top.
pub(super) static HARD_CHOICE: [Region; 4] = [
    at(Quadrant::TopLeft, "big"),
    at(Quadrant::TopRight, "hard"),
    at(Quadrant::BottomLeft, "no_brainer"),
    at(Quadrant::BottomRight, "apples_oranges"),
];

/// Speed or quality: easy to undo on the left, much at stake on top.
pub(super) static SPEED_OR_QUALITY: [Region; 4] = [
    at(Quadrant::TopLeft, "iterate"),
    at(Quadrant::TopRight, "get_it_right"),
    at(Quadrant::BottomLeft, "ship_it"),
    at(Quadrant::BottomRight, "good_enough"),
];

/// Cynefin: unordered domains on the left, ordered on the right, confusion in the middle.
pub(super) static CYNEFIN: [Region; 5] = [
    at(Quadrant::TopLeft, "complex"),
    at(Quadrant::TopRight, "complicated"),
    at(Quadrant::Centre, "confusion"),
    at(Quadrant::BottomLeft, "chaotic"),
    at(Quadrant::BottomRight, "clear"),
];

pub(super) const IMPACT_EFFORT_PROMPT: ToolPrompt = ToolPrompt {
    name: "Impact–effort matrix",
    brief: "It sorts ideas by how much difference they make against how much work they take, so the quick wins get done first and the money pits get dropped.",
    asks: &[
        ("quick_wins", "one idea that would make a big difference for little work, a quick win to do first"),
        ("big_bets", "one idea that would make a big difference but takes a lot of work, a big bet worth planning"),
        ("fill_ins", "one idea that takes little work but changes little, a fill-in for spare moments"),
        ("money_pits", "one idea that takes a lot of work for little difference, a money pit to avoid"),
    ],
};

pub(super) const HARD_CHOICE_PROMPT: ToolPrompt = ToolPrompt {
    name: "Hard choice model",
    brief: "It sorts the decisions inside a question by how much they matter and how easy their options are to compare, so little time goes on easy ones and enough on hard ones.",
    asks: &[
        ("big", "one decision in it that matters a lot but whose options can be compared on the facts, worth gathering data for"),
        ("hard", "one decision in it that matters a lot and whose options are on a par, settled by what you value most"),
        ("no_brainer", "one decision in it that matters little and has a clearly better option, to make at once"),
        ("apples_oranges", "one decision in it that matters little and whose options are hard to compare, where picking either and moving on is fine"),
    ],
};

pub(super) const SPEED_OR_QUALITY_PROMPT: ToolPrompt = ToolPrompt {
    name: "speed-or-quality grid",
    brief: "It sorts the parts of a piece of work by how much is at stake and how easily a mistake can be undone, so speed goes where mistakes are cheap and care where they are not.",
    asks: &[
        ("iterate", "one part where much is at stake but a mistake is easy to undo, to try in a small step and learn from"),
        ("get_it_right", "one part where much is at stake and a mistake is hard to undo, to slow down and get right"),
        ("ship_it", "one part where little is at stake and a mistake is easy to undo, to finish fast without polishing"),
        ("good_enough", "one part where little is at stake but a mistake is hard to undo, worth one quick check before it goes out"),
    ],
};

pub(super) const CYNEFIN_PROMPT: ToolPrompt = ToolPrompt {
    name: "Cynefin framework",
    brief: "It sorts the parts of a situation by how well cause and effect can be known, because each kind needs a different way to act: best practice, expert analysis, safe experiments or decisive action.",
    asks: &[
        ("complex", "one part of it where cause and effect show only afterwards, and the next step is a small, safe experiment"),
        ("complicated", "one part of it where cause and effect can be worked out with analysis or an expert, and the next step is to study it"),
        ("confusion", "one part of it where it is not yet clear which kind of situation it is, and the next step is to break it down"),
        ("chaotic", "one part of it where there is no clear cause and effect and things are getting worse, and the next step is to act at once to steady it"),
        ("clear", "one part of it where cause and effect are obvious to anyone, and the next step is the known best practice"),
    ],
};
