//! The first-run tour: seven illustrated steps (eight while it asks the user's name, U-59), one line each, that say what Simulacra is and
//! where things are; one of them connects a model (U-21). Skipping, finishing or opening the Agent Forge from its last step ends it;
//! the host remembers that, and Help › Take the tour opens it again.
//!
//! - `steps`: [`TOUR`], the steps.
//! - `overlay`: [`TourOverlay`], the dialog and its keys (arrows, Enter, Escape).
//! - `footer`: the buttons and the progress dots.
//! - `connect`: the "Connect a model" step: the model, Test connection, the switch.
//! - `name`: the "What should we call you?" step: the name and handle fields.

mod connect;
mod footer;
mod name;
mod overlay;
mod steps;

pub use connect::{ConnectActions, ConnectTest, ConnectView};
pub use overlay::{TourActions, TourOverlay};
pub use name::NameView;
pub use steps::{step_after, tour, TourStep, TourView, CONNECT_STEP, NAME_STEP, TOUR};

#[cfg(test)]
mod tests;
