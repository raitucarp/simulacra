//! The research canvas; see the parent module for the rules.

/// The screen, its board and its bar.
pub const CANVAS: &str = "canvas-root";
pub const CANVAS_BOARD: &str = "canvas-board";
pub const CANVAS_TOOLBAR: &str = "canvas-toolbar";
pub const CANVAS_SWITCHER: &str = "canvas-switcher";
pub const CANVAS_STICKY: &str = "canvas-sticky";
pub const CANVAS_GROUP: &str = "canvas-group";
pub const CANVAS_ARRANGE: &str = "canvas-arrange";
pub const CANVAS_VIEW: &str = "canvas-view";
pub const CANVAS_EXPORT: &str = "canvas-export";
/// `canvas-card:<post>`.
pub const CANVAS_CARD: &str = "canvas-card";
/// The connection type picker, and `canvas-link-type:<type>` for each type in it.
pub const CANVAS_LINK_PICKER: &str = "canvas-link-picker";
pub const CANVAS_LINK_TYPE: &str = "canvas-link-type";
pub const CANVAS_INSPECTOR: &str = "canvas-inspector";
/// The shelf, `canvas-shelf-tab:<tab>`, `canvas-shelf-row:<post>` and `canvas-shelf-add:<post>`.
pub const CANVAS_SHELF: &str = "canvas-shelf";
pub const CANVAS_SHELF_TAB: &str = "canvas-shelf-tab";
pub const CANVAS_SHELF_ROW: &str = "canvas-shelf-row";
pub const CANVAS_SHELF_ADD: &str = "canvas-shelf-add";
pub const CANVAS_MINIMAP: &str = "canvas-minimap";
pub const CANVAS_OUTLINE: &str = "canvas-outline";
/// The screen with no canvas open, and `canvas-template:<template>` for each picture card.
pub const CANVAS_EMPTY: &str = "canvas-empty";
pub const CANVAS_TEMPLATE: &str = "canvas-template";
/// A frame's board preview on its card, `canvas-frame-node:<post>`, and its "Open board"
/// button, `canvas-frame-open:<post>`.
pub const CANVAS_FRAME_NODE: &str = "canvas-frame-node";
pub const CANVAS_FRAME_OPEN: &str = "canvas-frame-open";
