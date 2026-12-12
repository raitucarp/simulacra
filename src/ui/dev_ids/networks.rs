//! Manage networks (U-59): the sheet, each network's actions (`<id>-<network id>`), the panes'
//! picks (`<id>-<post, profile, document or network id>`) and buttons.

/// The sheet.
pub const NETWORKS_SHEET: &str = "networks-sheet";
/// Per network: open it, rename, move content, merge, delete.
pub const NETWORKS_SWITCH: &str = "networks-open";
pub const NETWORKS_EDIT: &str = "networks-edit";
pub const NETWORKS_MOVE: &str = "networks-move";
pub const NETWORKS_MERGE: &str = "networks-merge";
pub const NETWORKS_DELETE: &str = "networks-delete";
/// The list's "Remove example content", "New network…" and Close.
pub const NETWORKS_EXAMPLES: &str = "networks-remove-examples";
pub const NETWORKS_CREATE: &str = "networks-create";
pub const NETWORKS_CLOSE: &str = "networks-close";
/// The panes: where content goes, the post choices, the thread picker and its rows, people and
/// documents to move, what happens to a deleted network's content.
pub const NETWORKS_TARGET: &str = "networks-target";
pub const NETWORKS_ALL_POSTS: &str = "networks-all-posts";
pub const NETWORKS_SOME_POSTS: &str = "networks-some-posts";
pub const NETWORKS_PICKER: &str = "networks-picker";
pub const NETWORKS_POST: &str = "networks-post";
pub const NETWORKS_PROFILE: &str = "networks-profile";
pub const NETWORKS_DOCUMENT: &str = "networks-document";
pub const NETWORKS_KEEP_CONTENT: &str = "networks-keep-content";
pub const NETWORKS_DROP_CONTENT: &str = "networks-drop-content";
/// The panes' Back, Save and main button (Move, Merge, Delete network).
pub const NETWORKS_BACK: &str = "networks-back";
pub const NETWORKS_SAVE: &str = "networks-save";
pub const NETWORKS_RUN: &str = "networks-run";

/// Every id above (chained to the catalogue by the capture targets).
pub const NETWORK_IDS: &[&str] = &[
    NETWORKS_SHEET, NETWORKS_SWITCH, NETWORKS_EDIT, NETWORKS_MOVE, NETWORKS_MERGE, NETWORKS_DELETE, NETWORKS_EXAMPLES, NETWORKS_CREATE, NETWORKS_CLOSE,
    NETWORKS_TARGET, NETWORKS_ALL_POSTS, NETWORKS_SOME_POSTS, NETWORKS_PICKER, NETWORKS_POST, NETWORKS_PROFILE, NETWORKS_DOCUMENT, NETWORKS_KEEP_CONTENT,
    NETWORKS_DROP_CONTENT, NETWORKS_BACK, NETWORKS_SAVE, NETWORKS_RUN,
];
