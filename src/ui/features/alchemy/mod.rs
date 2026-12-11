//! Alchemy: the node editor for text, an alchemist's bench. An infinite canvas (the Mind
//! Graph's viewport and pointer helpers) with a grid and a minimap; nodes with a family-tinted
//! header, typed sockets, inline settings and a live preview strip; bezier links with reroute
//! dots; box select, labelled groups, mute and bypass; the nested Add menu (Shift+A or a
//! right-click) with search on top; a properties sidebar; and a run bar. With no graph open
//! it shows the starter recipes and the saved graphs.
//!
//! The panel runs graphs itself over a library snapshot; the shell saves specs, sends agents'
//! nodes through the generation queue and writes outputs ([`AlchemyEvent`]).

mod add_menu;
mod canvas;
mod editing;
mod failure;
mod gallery;
mod geometry;
pub mod icons;
mod input;
mod keys;
mod kinds;
mod minimap;
pub mod labels;
mod node_card;
mod overlay;
mod paint;
mod panel;
mod params;
mod run_bar;
mod sidebar;
mod sidebar_params;
#[cfg(test)]
mod tests;

pub use panel::{AlchemyPanel, Choices, RunState};

use crate::domain::alchemy::{AiRequest, AlchemySpec, RecipeKey, Writing};
use crate::domain::PostId;

/// Requests the shell handles for the bench.
#[derive(Debug, Clone, PartialEq)]
pub enum AlchemyEvent {
    /// Start a graph (from a recipe, or empty) and open it.
    New(Option<RecipeKey>),
    /// Open a saved graph.
    Open(PostId),
    /// Save the open graph's spec.
    Save(PostId, AlchemySpec),
    /// Ask agents for the waiting requests of a graph.
    Ask(PostId, Vec<AiRequest>),
    /// Write the outputs of a graph as posts.
    Write(PostId, Vec<Writing>),
    /// Stop waiting for the answers asked for a graph (U-14): late ones are not kept.
    Stop(PostId),
}
