//! Interactive Mind Graph: a pan/zoom canvas over the cached force-directed scene of the
//! active network, plus the paint helpers the sidebar mini graph reuses.

mod details;
mod geometry;
mod header;
mod keys; // P15
pub(crate) mod input; // alchemy and research canvases reuse the pointer helpers
mod labels;
mod legend;
mod menu; // M1
pub(crate) mod paint;
mod property_edges; // post properties
mod panel;
mod render;
mod strokes;
pub(crate) mod viewport;
#[cfg(test)]
mod tests;

pub use panel::{MindGraphEvent, MindGraphPanel};
