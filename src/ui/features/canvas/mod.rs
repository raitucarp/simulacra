//! The research canvas: any post placed anywhere on a board, gathered into groups, joined
//! by typed connections, with sticky notes written in place. The board pans and zooms through
//! the Mind Graph's viewport; the shell supplies the posts and keeps every change.

mod board;
mod cards;
mod empty;
mod events;
mod export;
mod frame_node;
mod input;
mod keys;
mod labels;
mod link_controls;
pub(crate) mod link_geometry;
mod link_inspector;
mod link_paint;
mod link_picker;
mod menus;
mod ops;
mod overview;
mod paint;
mod panel;
mod render;
mod shelf;
mod toolbar;
mod undo; // U-07
mod view_ops;
mod zoom; // P15
#[cfg(test)]
mod tests;
#[cfg(test)]
mod frame_node_tests;

pub use events::{CanvasData, CanvasEvent, CardInfo, FrameNode, OpenCanvas, ShelfData, ShelfRow};
pub use export::board_svg;
pub use panel::CanvasPanel;
