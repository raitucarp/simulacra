//! Frames shaped as trees (issue tree, fishbone, first principles and its five whys): the
//! scrolling tree, its root, the controls under each piece and the mode switch.

/// The tree's sideways scroller and its root card (the question, or a fishbone's head).
pub const FRAME_TREE: &str = "frame-tree";
pub const FRAME_TREE_ROOT: &str = "frame-tree-root";
/// `frame-node-add:<post>` (write a piece under it), `frame-node-ask:<post>` (ask an agent
/// for one) and `frame-node-fold:<post>` (fold or unfold its branches).
pub const FRAME_NODE_ADD: &str = "frame-node-add";
pub const FRAME_NODE_ASK: &str = "frame-node-ask";
pub const FRAME_NODE_FOLD: &str = "frame-node-fold";
/// `frame-mode:<mode>`, one button per mode of the board.
pub const FRAME_MODE: &str = "frame-mode";
