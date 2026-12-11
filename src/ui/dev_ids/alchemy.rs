//! Alchemy: the bench, its nodes, the Add overlay, the sidebar, the run bar and the gallery;
//! see the parent module for the rules.

/// The screen, its canvas, `alchemy-node:<id>` and `alchemy-group:<index>`.
pub const ALCHEMY: &str = "alchemy";
pub const ALCHEMY_CANVAS: &str = "alchemy-canvas";
pub const ALCHEMY_NODE: &str = "alchemy-node";
pub const ALCHEMY_GROUP: &str = "alchemy-group";
/// The Add overlay and its search matches `alchemy-add-match:<index>`.
pub const ALCHEMY_ADD: &str = "alchemy-add";
pub const ALCHEMY_ADD_MATCH: &str = "alchemy-add-match";
/// The sidebar, a setting's `alchemy-param:<key>` controls and `alchemy-pick:<value>` choices.
pub const ALCHEMY_SIDEBAR: &str = "alchemy-sidebar";
pub const ALCHEMY_PARAM: &str = "alchemy-param";
pub const ALCHEMY_PICK: &str = "alchemy-pick";
pub const ALCHEMY_MUTE: &str = "alchemy-mute";
pub const ALCHEMY_BYPASS: &str = "alchemy-bypass";
/// A failed agent node's Retry, `alchemy-retry:<node>`.
pub const ALCHEMY_RETRY: &str = "alchemy-retry";
/// The run bar.
pub const ALCHEMY_RUN: &str = "alchemy-run";
pub const ALCHEMY_WRITE: &str = "alchemy-write";
/// Stop while agents are asked, and Redo of an agent's answer in the sidebar (U-14).
pub const ALCHEMY_STOP: &str = "alchemy-stop";
pub const ALCHEMY_REDO: &str = "alchemy-redo";
pub const ALCHEMY_ZOOM_IN: &str = "alchemy-zoom-in";
pub const ALCHEMY_ZOOM_OUT: &str = "alchemy-zoom-out";
pub const ALCHEMY_FIT: &str = "alchemy-fit";
pub const ALCHEMY_CLOSE: &str = "alchemy-close";
/// The gallery: `alchemy-recipe:<key>`, the empty graph and `alchemy-saved:<post>`.
pub const ALCHEMY_GALLERY: &str = "alchemy-gallery";
pub const ALCHEMY_RECIPE: &str = "alchemy-recipe";
pub const ALCHEMY_NEW_EMPTY: &str = "alchemy-new-empty";
pub const ALCHEMY_SAVED: &str = "alchemy-saved";

/// Every id above (chained to the catalogue by the capture targets).
pub const ALCHEMY_IDS: &[&str] = &[
    ALCHEMY, ALCHEMY_CANVAS, ALCHEMY_NODE, ALCHEMY_GROUP, ALCHEMY_ADD, ALCHEMY_ADD_MATCH, ALCHEMY_SIDEBAR, ALCHEMY_PARAM, ALCHEMY_PICK, ALCHEMY_MUTE,
    ALCHEMY_BYPASS, ALCHEMY_RUN, ALCHEMY_WRITE, ALCHEMY_ZOOM_IN, ALCHEMY_ZOOM_OUT, ALCHEMY_FIT, ALCHEMY_CLOSE, ALCHEMY_GALLERY, ALCHEMY_RECIPE,
    ALCHEMY_NEW_EMPTY, ALCHEMY_SAVED, ALCHEMY_RETRY, ALCHEMY_STOP, ALCHEMY_REDO,
];
