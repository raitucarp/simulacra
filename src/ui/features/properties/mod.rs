//! Post properties in the interface: `key → post` attributes such as `source` or `next`.
//!
//! - [`block`]: the compact block under a post's body: a chip per property (key, the live
//!   title of its target with the target's kind icon and author, a version badge when pinned),
//!   a hover card preview, a click opens the target; many collapse to the first few and "+N".
//! - [`menu`]: "…" ▸ Organize ▸ Properties ▸ Add property…, the recent keys, Manage….
//! - [`picker`]: the two-step picker (a key with suggestions, then a post found by its words);
//!   [`manage`]: every property of a post, reordered or removed, with the guide card.
//! - [`inspector`]: the inspector's Properties part (folded when empty, P19); [`links`]: its
//!   "Used as 'source' by 3 posts" groups, shown under the inspector's "Links here".
//! - [`table`]: a set of posts as a table whose columns are property keys.

pub mod inspector;
pub mod links;
pub mod block;
pub mod chip;
pub mod keys;
pub mod manage;
pub mod menu;
pub mod picker;
pub mod table;
#[cfg(test)]
mod tests;

pub use block::render_property_block;
pub use manage::{render_manage_sheet, ManageDialog};
pub use picker::{render_picker_sheet, Candidate, PickerDialog, PickerStep};

use crate::domain::PostId;

/// Chips a block shows before "+N".
pub const VISIBLE_CHIPS: usize = 4;
/// Recent keys offered in the post menu.
pub const RECENT_KEYS: usize = 5;

/// One interaction with post properties, carried to the shell as `DataEvent::Property`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyEvent {
    /// Opens the picker on the post; with a key it starts at the post step.
    Add(PostId, Option<String>),
    /// Opens the sheet of every property of the post.
    Manage(PostId),
    /// The picker: picks a key (going on to the post step), goes back, picks (or drops) a post,
    /// pins the property to the post's current version or not, saves, closes.
    PickKey(String),
    BackToKey,
    PickTarget(PostId),
    TogglePin,
    Save,
    Close,
    /// Removes or moves (`from`, `to`) one property of the post.
    Remove(PostId, usize),
    Move(PostId, usize, usize),
    /// Expands or folds one key's backlinks in the inspector.
    ToggleBacklinks(String),
    /// Opens a post (a chip's target, a backlink).
    Open(PostId),
}

/// What every card shares about properties, gathered once per render.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PropertySource {
    /// The keys used most recently (the post menu's quick list).
    pub recent_keys: Vec<String>,
    /// The backlink groups expanded in the inspector, by key.
    pub open_backlinks: Vec<String>,
}
