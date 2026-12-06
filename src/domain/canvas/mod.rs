//! Research canvases: a canvas is a post (of the canvas kind) whose `kind_json` places other
//! posts anywhere on an endless board, sorts them into labelled groups and joins them with
//! typed connections. Being a post, a canvas is versioned, searchable and can be filed; the
//! same post can sit on any number of canvases. Everything here is pure:
//!
//! - [`spec`]: what a canvas holds (items, groups, connections), stored as JSON;
//! - [`link`]: a connection's type, direction, anchors and why post;
//! - [`style`]: how a connection is drawn (pattern, thickness, colour, routing);
//! - [`validate`]: which connections can be drawn, and tidying after removals;
//! - [`groups`]: labelled regions that nest;
//! - [`geometry`]: rectangles in board units, item sizes, anchor points;
//! - [`layout`]: snap to grid, alignment guides, arrange (grid, tidy, radial), expand;
//! - [`lod`]: how much of a card shows at a zoom;
//! - [`templates`]: starter boards;
//! - [`derived`]: links that come from elsewhere (post properties) and are drawn, not stored.

pub mod arrange;
pub mod derived;
pub mod geometry;
pub mod groups;
pub mod layout;
pub mod link;
pub mod lod;
pub mod paste;
pub mod spec;
pub mod style;
pub mod templates;
pub mod validate;

#[cfg(test)]
mod tests;

pub use derived::{derived_links, PropertyLink};
pub use geometry::{BoardRect, Side};
pub use link::{Connection, Dash, Direction, LinkKind, LineStyle, Routing, Weight};
pub use lod::Detail;
pub use spec::{CanvasGroup, CanvasItem, CanvasSpec};
pub use templates::Template;
pub use validate::LinkProblem;
