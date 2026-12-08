//! The bench's plain types: what settings choose from, where a run stands, and the pointer
//! gesture in progress.

use crate::domain::alchemy::Pin;
use crate::domain::PostId;

/// What the settings of sources and outputs choose from: agents, collections, frames,
/// publications, saved graphs.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Choices {
    /// `(profile id, name)` of the network's agents.
    pub agents: Vec<(String, String)>,
    /// `(collection id, name)`.
    pub collections: Vec<(String, String)>,
    /// `(frame post id, question)`, newest first.
    pub frames: Vec<(String, String)>,
    /// `(publication post id, title)`, newest first.
    pub publications: Vec<(String, String)>,
    /// `(graph post id, title)`, newest first.
    pub graphs: Vec<(PostId, String)>,
}

/// Where a run stands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RunState {
    #[default]
    Idle,
    /// Agents were asked `asked` questions; `answered` came back.
    Asking { asked: usize, answered: usize },
    /// The outputs were written as this many posts.
    Wrote(usize),
}

/// A pointer gesture in progress (positions in window pixels unless noted).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gesture {
    Pan { origin: (f32, f32), pan: (f32, f32) },
    /// Moving the selection; `last` is the last bench point (whole units moved so far).
    Move { last: (f32, f32), moved: bool },
    /// Dragging a new link from an output.
    Link { from: Pin, at: (f32, f32) },
    /// Box select from `origin` to `at`.
    Select { origin: (f32, f32), at: (f32, f32) },
    /// Dragging a reroute dot.
    Reroute { to: Pin, index: usize },
}

