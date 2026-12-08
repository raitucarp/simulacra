//! The step-flow tools (shape [`Shape::Steps`](super::Shape)): productive thinking, inversion,
//! situation–behaviour–impact, the OODA loop and the conflict resolution diagram. Their places
//! are steps taken in order ([`Place::Step`] counts from the first), so the board marks the
//! next one ("you are here") and agents fill a step from the ones before it.
//!
//! The conflict diagram is laid out as two wants, two needs and one goal, but its steps keep
//! the order it is filled in: the wants, the needs behind them, the shared goal, a way out.

mod prompts;
#[cfg(test)]
mod tests;

pub(super) use prompts::tool_prompt;
pub use prompts::step_name;

use super::outputs::PieceOutput;
use super::place::{Place, Region};
use super::tool::ToolKey;

const fn step(index: u8, key: &'static str) -> Region {
    Region::new(Place::Step(index), key)
}

static PRODUCTIVE_THINKING: [Region; 6] = [step(0, "going_on"), step(1, "success"), step(2, "question"), step(3, "answers"), step(4, "forge"), step(5, "resources")];
static INVERSION: [Region; 3] = [step(0, "goal"), step(1, "fail"), step(2, "avoid")];
static SBI: [Region; 3] = [step(0, "situation"), step(1, "behaviour"), step(2, "impact")];
static OODA_LOOP: [Region; 4] = [step(0, "observe"), step(1, "orient"), step(2, "decide"), step(3, "act")];
static CONFLICT_RESOLUTION: [Region; 6] = [step(0, "want_a"), step(1, "want_b"), step(2, "need_a"), step(3, "need_b"), step(4, "goal"), step(5, "way_out")];

/// The steps of a step-flow `tool`, in order (none for any other tool).
pub fn regions(tool: ToolKey) -> &'static [Region] {
    match tool {
        ToolKey::ProductiveThinking => &PRODUCTIVE_THINKING,
        ToolKey::Inversion => &INVERSION,
        ToolKey::Sbi => &SBI,
        ToolKey::OodaLoop => &OODA_LOOP,
        ToolKey::ConflictResolution => &CONFLICT_RESOLUTION,
        _ => &[],
    }
}

/// Whether `tool`'s places are steps taken in order.
pub fn is_ordered(tool: ToolKey) -> bool {
    !regions(tool).is_empty()
}

/// Whether `tool` goes round again after its last step (the OODA loop).
pub fn loops(tool: ToolKey) -> bool {
    tool == ToolKey::OodaLoop
}

/// The step to work on next: the first that holds no piece (`filled` says which do); once
/// every step holds one, a loop starts again from its first and any other tool is done.
pub fn next_step(tool: ToolKey, filled: impl Fn(&Place) -> bool) -> Option<&'static Region> {
    let steps = regions(tool);
    steps.iter().find(|region| !filled(&region.place)).or_else(|| steps.first().filter(|_| loops(tool)))
}

/// What a piece at `place` of a step-flow `tool` can become.
pub(super) fn output_of(tool: ToolKey, place: &Place) -> Option<PieceOutput> {
    let key = super::regions::region_at(tool, place)?.key;
    match (tool, key) {
        (ToolKey::Sbi, _) => Some(PieceOutput::Reply),
        (ToolKey::OodaLoop, "act") => Some(PieceOutput::Todo { due: Some("today") }),
        (ToolKey::Inversion, "avoid") | (ToolKey::ProductiveThinking, "resources") | (ToolKey::ConflictResolution, "way_out") => Some(PieceOutput::Todo { due: None }),
        _ => None,
    }
}

/// The texts at each step of `tool`, in step order, one line per step (pieces of one step
/// joined), skipping empty steps.
fn step_texts<'a>(tool: ToolKey, pieces: &'a [(Place, String)]) -> impl Iterator<Item = (&'static Region, String)> + 'a {
    regions(tool).iter().filter_map(move |region| {
        let texts: Vec<&str> = pieces.iter().filter(|(place, text)| place == &region.place && !text.trim().is_empty()).map(|(_, text)| text.trim()).collect();
        (!texts.is_empty()).then(|| (region, texts.join(" ")))
    })
}

/// The steps that come before `place`: the earlier ones, or for a loop's first step once
/// others hold pieces, the whole last round.
fn before(tool: ToolKey, place: &Place) -> Vec<&'static Place> {
    let steps = regions(tool);
    let Some(index) = steps.iter().position(|region| &region.place == place) else { return Vec::new() };
    let earlier = if index == 0 && loops(tool) { &steps[1..] } else { &steps[..index] };
    earlier.iter().map(|region| &region.place).collect()
}

/// What an agent filling `place` of a step-flow `tool` builds on: each earlier step, in
/// order, with what it holds (empty when nothing before it holds a piece).
pub fn so_far_line(tool: ToolKey, place: &Place, pieces: &[(Place, String)]) -> String {
    let earlier = before(tool, place);
    let lines: Vec<String> = step_texts(tool, pieces).filter(|(region, _)| earlier.contains(&&region.place)).map(|(region, text)| format!("- {}: \"{text}\"", step_name(region.key))).collect();
    if lines.is_empty() {
        return String::new();
    }
    format!("Build on what the steps before it hold, in order:\n{}", lines.join("\n"))
}

/// A reply drafted from every step of a `tool` whose pieces become one (the feedback of a
/// situation–behaviour–impact frame): one paragraph per step, in order.
pub fn draft_of(tool: ToolKey, pieces: &[(Place, String)]) -> Option<String> {
    if !regions(tool).iter().any(|region| output_of(tool, &region.place) == Some(PieceOutput::Reply)) {
        return None;
    }
    let paragraphs: Vec<String> = step_texts(tool, pieces).map(|(_, text)| text).collect();
    (!paragraphs.is_empty()).then(|| paragraphs.join("\n\n"))
}
