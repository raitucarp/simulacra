//! The first-run tour: six illustrated steps, one line each, that say what Simulacra is and
//! where things are. Skipping, finishing or opening the Agent Forge from its last step ends it;
//! the host remembers that, and Help › Take the tour opens it again.
//!
//! - `steps`: [`TOUR`], the steps.
//! - `overlay`: [`TourOverlay`], the dialog and its keys (arrows, Enter, Escape).
//! - `footer`: the buttons and the progress dots.

mod footer;
mod overlay;
mod steps;

pub use overlay::{TourActions, TourOverlay};
pub use steps::{step_after, TourStep, TOUR};

#[cfg(test)]
mod tests;
