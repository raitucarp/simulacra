//! Modes: a tool whose board can be worked two ways keeps one set of places per mode, and
//! the frame's `mode` setting says which shows (First principles, and its Five whys). Each
//! mode's pieces stay put while another shows. A mode may be a chain: agents fill it one
//! link at a time, each told the link before.
//!
//! To give a tool modes: a row in [`MODES`]; its first mode is the default. Mode names are
//! persisted: never rename one.

use super::place::{Place, Region};
use super::regions::regions;
use super::spec::FrameSpec;
use super::tool::ToolKey;
use super::tree::TreePiece;

/// The setting holding the mode shown.
pub const MODE: &str = "mode";

/// One mode of a tool: its name, the keys of its places, and whether it is a chain.
struct Mode {
    tool: ToolKey,
    name: &'static str,
    keys: &'static [&'static str],
    chain: bool,
}

const MODES: &[Mode] = &[
    Mode { tool: ToolKey::FirstPrinciples, name: "principles", keys: &["assumption", "truth", "rebuild"], chain: false },
    Mode { tool: ToolKey::FirstPrinciples, name: "five_whys", keys: &["why_1", "why_2", "why_3", "why_4", "why_5"], chain: true },
];

fn of(tool: ToolKey) -> impl Iterator<Item = &'static Mode> {
    MODES.iter().filter(move |mode| mode.tool == tool)
}

/// The modes of `tool`, default first (none for a tool with one way).
pub fn modes(tool: ToolKey) -> Vec<&'static str> {
    of(tool).map(|mode| mode.name).collect()
}

/// The mode `spec` shows: its setting when it names one of the tool's modes, else the
/// default (`None` for a tool with one way).
pub fn mode_of(spec: &FrameSpec) -> Option<&'static str> {
    let set = spec.setting::<String>(MODE);
    let mut all = of(spec.tool);
    let first = of(spec.tool).next().map(|mode| mode.name);
    all.find(|mode| set.as_deref() == Some(mode.name)).map(|mode| mode.name).or(first)
}

/// The mode the region `key` of `tool` belongs to (`None` when the tool has one way).
pub fn region_mode(tool: ToolKey, key: &str) -> Option<&'static str> {
    of(tool).find(|mode| mode.keys.contains(&key)).map(|mode| mode.name)
}

/// The fixed places of `tool` shown in `mode`, in reading order.
pub fn regions_in(tool: ToolKey, mode: Option<&str>) -> impl Iterator<Item = &'static Region> + '_ {
    regions(tool).iter().filter(move |region| mode.is_none() || region_mode(tool, region.key).is_none_or(|of| Some(of) == mode))
}

/// Whether `mode` of `tool` is a chain (each link answers the one before).
pub fn is_chain(tool: ToolKey, mode: Option<&str>) -> bool {
    of(tool).any(|found| Some(found.name) == mode && found.chain)
}

/// The places "Ask agents to fill in" asks for in `mode`: every fixed place, except in a
/// chain, which grows one link at a time: only its first empty step (none once full).
pub fn ask_places<P: TreePiece>(tool: ToolKey, mode: Option<&str>, pieces: &[P]) -> Vec<Place> {
    let places = regions_in(tool, mode).map(|region| region.place.clone());
    if !is_chain(tool, mode) {
        return places.collect();
    }
    places.filter(|place| !pieces.iter().any(|piece| piece.tree_place() == place)).take(1).collect()
}
