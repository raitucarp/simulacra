//! Frames: the map-shaped boards (connection circles, feedback loops, concept maps).

/// The square a map is drawn in.
pub const FRAME_MAP: &str = "frame-map";
/// `frame-map-node:<post>` (a piece's card) and its `frame-map-link:<post>` handle.
pub const FRAME_MAP_NODE: &str = "frame-map-node";
pub const FRAME_MAP_LINK: &str = "frame-map-link";
/// `frame-map-chip:<link>`, opening the link's menu.
pub const FRAME_MAP_CHIP: &str = "frame-map-chip";
/// Stops drawing a link.
pub const FRAME_MAP_CANCEL: &str = "frame-map-cancel";
/// The R or B badge of a feedback loop.
pub const FRAME_MAP_BADGE: &str = "frame-map-badge";
/// `frame-map-keep:<post>` and `frame-map-drop:<post>`: an agent's suggested link.
pub const FRAME_MAP_KEEP: &str = "frame-map-keep";
pub const FRAME_MAP_DROP: &str = "frame-map-drop";
/// The field of a link's own words.
pub const FRAME_MAP_NAME_SAVE: &str = "frame-map-name-save";
pub const FRAME_MAP_NAME_CANCEL: &str = "frame-map-name-cancel";
