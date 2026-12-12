//! Post properties; see the parent module for the rules.

/// `property-block:<post>`: the chips under a post's body.
pub const PROPERTY_BLOCK: &str = "property-block";
/// The two-step picker and the sheet of every property of a post.
pub const PROPERTY_PICKER: &str = "property-picker";
pub const PROPERTY_MANAGE: &str = "property-manage";
/// The inspector's Properties part and its fold (P19: folded when the post has none).
pub const PROPERTY_INSPECTOR: &str = "property-inspector";
pub const PROPERTY_INSPECTOR_TOGGLE: &str = "property-inspector-toggle";
/// P19: the thread inspector's reply tree and its one "Links here" part.
pub const THREAD_REPLIES: &str = "thread-replies";
pub const LINKS_HERE: &str = "links-here";
/// The thread inspector's scrolling body, and its "Show N more replies" / "Show fewer" buttons.
pub const THREAD_SCROLL: &str = "focus-thread-scroll-stream";
pub const THREAD_REPLIES_TOGGLE: &str = "btn-toggle-inspector-replies";
pub const THREAD_MORE_REPLIES: &str = "btn-more-inspector-replies";
/// A set of posts as a table of property keys, and the switch to it.
pub const PROPERTY_TABLE: &str = "property-table";
pub const PROPERTY_TABLE_TOGGLE: &str = "property-table-toggle";
/// The Mind Graph's switch for property edges.
pub const GRAPH_PROPERTY_EDGES: &str = "graph-property-edges";
