//! The levels tools (`Shape::Levels`): ladder of inference, abstraction ladder, iceberg,
//! Minto pyramid and second-order thinking. Their levels are worked one at a time, in each
//! tool's own order: agents asked to fill a frame in fill only the next level that still wants
//! pieces, and each is shown what the levels before it hold, so the frame climbs or descends
//! rung by rung (Minto: the answer, then its arguments, then the evidence).

pub mod places;
pub mod prompts;

use super::place::Place;
use super::regions::regions;
use super::tool::ToolKey;

/// One level in the order it is filled: its region key, its name for agents (in English, like
/// every prompt) and how many pieces it wants before the next level is started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    pub key: &'static str,
    pub name: &'static str,
    pub want: usize,
}

const fn level(key: &'static str, name: &'static str, want: usize) -> Level {
    Level { key, name, want }
}

/// Down the ladder: from the actions a conclusion drives to the facts it started from.
static LADDER_OF_INFERENCE: [Level; 7] = [level("actions", "Actions", 1), level("beliefs", "Beliefs", 1), level("conclusions", "Conclusions", 1), level("assumptions", "Assumptions", 1), level("meanings", "Meanings", 1), level("selected", "Selected facts", 1), level("data", "Observable facts", 1)];
/// From the problem as stated, one rung up (why) and one down (how), then the next ones.
static ABSTRACTION_LADDER: [Level; 5] = [level("problem", "The problem", 1), level("why", "Why", 1), level("how", "How", 1), level("purpose", "The purpose behind it", 1), level("act", "A first action", 1)];
/// From what can be seen down to what holds it in place.
static ICEBERG: [Level; 4] = [level("events", "Events", 1), level("patterns", "Patterns", 1), level("structures", "Structures", 1), level("models", "Mental models", 1)];
/// The answer first, then its arguments, then the evidence.
static MINTO_PYRAMID: [Level; 3] = [level("answer", "The answer", 1), level("arguments", "Arguments", 3), level("evidence", "Evidence", 3)];
/// Consequences spreading out: more of them at each order.
static SECOND_ORDER: [Level; 3] = [level("first", "First-order consequences", 1), level("second", "Second-order consequences", 2), level("third", "Third-order consequences", 3)];

/// Most pieces of one level quoted to an agent.
const QUOTED_PER_LEVEL: usize = 3;

/// The order `tool`'s levels are filled in (empty for a tool whose places fill all at once).
pub fn fill_order(tool: ToolKey) -> &'static [Level] {
    match tool {
        ToolKey::LadderOfInference => &LADDER_OF_INFERENCE,
        ToolKey::AbstractionLadder => &ABSTRACTION_LADDER,
        ToolKey::Iceberg => &ICEBERG,
        ToolKey::MintoPyramid => &MINTO_PYRAMID,
        ToolKey::SecondOrder => &SECOND_ORDER,
        _ => &[],
    }
}

fn place_of(tool: ToolKey, key: &str) -> Option<Place> {
    regions(tool).iter().find(|region| region.key == key).map(|region| region.place.clone())
}

/// The places to ask agents for when the whole of `tool`'s frame is to be filled in, given
/// how many pieces each place holds: every place for most tools; for a levels tool only the
/// next level that wants pieces (once per missing piece), or one more on its last level.
pub fn places_to_ask(tool: ToolKey, count: impl Fn(&Place) -> usize) -> Vec<Place> {
    let order = fill_order(tool);
    if order.is_empty() {
        return regions(tool).iter().map(|region| region.place.clone()).collect();
    }
    for level in order {
        let Some(place) = place_of(tool, level.key) else { continue };
        let have = count(&place);
        if have < level.want {
            return vec![place; level.want - have];
        }
    }
    order.last().and_then(|level| place_of(tool, level.key)).into_iter().collect()
}

fn quoted<'a>(place: &Place, pieces: &'a [(Place, String)]) -> Vec<&'a str> {
    pieces.iter().filter(|(at, _)| at == place).filter_map(|(_, text)| text.lines().map(str::trim).find(|line| !line.is_empty())).take(QUOTED_PER_LEVEL).collect()
}

fn quote(texts: &[&str]) -> String {
    texts.iter().map(|text| format!("\"{text}\"")).collect::<Vec<_>>().join("; ")
}

/// What an agent filling `place` of a levels tool is shown of the frame so far (the first line
/// of each piece): the pieces of the levels before it, in order, and those already at its own
/// level (so it adds a different one). `None` for other tools, or when nothing is there yet.
pub fn levels_so_far(tool: ToolKey, place: &Place, pieces: &[(Place, String)]) -> Option<String> {
    let order = fill_order(tool);
    let here = order.iter().position(|level| place_of(tool, level.key).as_ref() == Some(place))?;
    let earlier: Vec<String> = order[..here]
        .iter()
        .filter_map(|level| {
            let texts = quoted(&place_of(tool, level.key)?, pieces);
            (!texts.is_empty()).then(|| format!("{}: {}.", level.name, quote(&texts)))
        })
        .collect();
    let siblings = quoted(place, pieces);
    let mut parts = Vec::new();
    if !earlier.is_empty() {
        parts.push(format!("Work one level at a time and build on the levels so far. {}", earlier.join(" ")));
    }
    if !siblings.is_empty() {
        parts.push(format!("Already at this level, so write a different one: {}.", quote(&siblings)));
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

#[cfg(test)]
mod tests;
