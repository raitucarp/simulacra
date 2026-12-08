//! Frames: the untools.co thinking tools, rebuilt so posts are the building block. A frame is
//! a post (of the frame kind) whose text is the question; every piece is a short reply post
//! holding a [`Slot`], or an existing post linked in. Agents can fill pieces in, and pieces
//! can turn into posts (to-dos). Everything here is pure:
//!
//! - [`tool`]: the 25 tools, each with its [`Family`] and [`Shape`], and which are [`READY`];
//! - [`place`]: where a piece sits; [`regions`]: each tool's fixed places;
//! - [`spec`]: what a frame post stores; [`prompts`]: what agents are told;
//! - [`outputs`]: what a piece can become;
//! - [`table`], [`matrix`], [`zwicky`]: the cells, numbers and picks of table boards;
//! - [`views_tools`]: the places and prompts of six hats, the decision matrix and the Zwicky box;
//! - [`links`]: arrows between pieces (signed or labelled), [`loops`]: the feedback loops they
//!   close, [`layout`]: where map pieces sit, [`suggest`]: what agents suggest on maps.
//! - [`levels`]: the levels tools, and the order agents fill their levels in;
//! - [`tree`]: pieces under pieces (trees), and what agents are told of them;
//! - [`modes`]: a tool worked two ways (First principles and its Five whys).
//!
//! Adding a tool: its places in `regions.rs`, its prompts in `prompts.rs`, its outputs (if
//! any) in `outputs.rs`, then add it to [`READY`]. A family keeps its places and prompts in a
//! file of its own (as `grid_tools.rs`), so `regions.rs` and `prompts.rs` only route to them.
//! The UI side is in `ui/features/frames`.

pub mod layout;
pub mod links;
pub mod loops;
mod grid_tools;
pub mod levels;
pub mod matrix;
pub mod modes;
pub mod outputs;
pub mod place;
pub mod prompts;
pub mod regions;
pub mod spec;
pub mod suggest;
pub mod system_tools;
pub mod steps;
pub mod table;
pub mod tool;
pub mod tree;
pub mod views_tools;
pub mod zwicky;

#[cfg(test)]
mod grid_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_views;
#[cfg(test)]
#[path = "tests/links.rs"]
mod tests_links;
#[cfg(test)]
mod tests_tree;

pub use layout::{clamp_spot, grid_spot, ring_spot, Spot};
pub use links::{link_style, LinkStyle, PieceLink, Sign};
pub use loops::{find_loops, main_loop, FeedbackLoop, LoopKind};
pub use levels::{fill_order, levels_so_far, places_to_ask, Level};
pub use matrix::{leading_score, Matrix};
pub use modes::{ask_places, is_chain, mode_of, modes, region_mode, regions_in, MODE};
pub use outputs::{output_of, todo_line, PieceOutput};
pub use place::{Place, Quadrant, Region, Slot};
pub use prompts::{fill_in_line, fill_in_line_with, tool_prompt, ToolPrompt, PIECE_WORDS};
pub use regions::{move_targets, region_at, regions};
pub use spec::{spec_from_json, FrameLink, FrameSpec};
pub use suggest::{agent_line, split_reply, LinkSuggestion};
pub use steps::{draft_of, next_step, so_far_line};
pub use table::{places_to_fill, TableEdit, TableSize};
pub use tool::{Family, Shape, ToolKey, READY};
pub use tree::{fill_context, place_key, FillContext, TreePiece};
pub use views_tools::context_line;
pub use zwicky::{combination, combination_text, Choice};
