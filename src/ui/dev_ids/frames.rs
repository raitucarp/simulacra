//! Frames: the board, its slots and pieces, the timeline card and the gallery; see the parent
//! module for the rules.

/// The board, its Back and "Ask agents to fill in".
pub const FRAME_BOARD: &str = "frame-board";
pub const FRAME_BACK: &str = "frame-back";
pub const FRAME_ASK: &str = "frame-ask";
/// `frame-slot:<region>`, its `frame-slot-ask:<region>` and `frame-slot-write:<region>`.
pub const FRAME_SLOT: &str = "frame-slot";
pub const FRAME_SLOT_ASK: &str = "frame-slot-ask";
pub const FRAME_SLOT_WRITE: &str = "frame-slot-write";
pub const FRAME_WRITE_ADD: &str = "frame-write-add";
pub const FRAME_WRITE_CANCEL: &str = "frame-write-cancel";
/// `frame-piece:<post>` and its `frame-piece-menu:<post>`.
pub const FRAME_PIECE: &str = "frame-piece";
pub const FRAME_PIECE_MENU: &str = "frame-piece-menu";
/// `frame-card-open:<post>` on the timeline.
pub const FRAME_CARD_OPEN: &str = "frame-card-open";
/// The gallery sheet, `frame-gallery-tab:<family>`, `frame-gallery-card:<tool>` and its buttons.
pub const FRAME_GALLERY: &str = "frame-gallery";
pub const FRAME_GALLERY_TAB: &str = "frame-gallery-tab";
pub const FRAME_GALLERY_CARD: &str = "frame-gallery-card";
pub const FRAME_GALLERY_CLOSE: &str = "frame-gallery-close";
pub const FRAME_GALLERY_BACK: &str = "frame-gallery-back";
pub const FRAME_GALLERY_START: &str = "frame-gallery-start";
/// A step of a step-flow board (suffixed with its region key) and the "you are here" mark.
pub const FRAME_STEP: &str = "frame-step";
pub const FRAME_STEP_HERE: &str = "frame-step-here";
