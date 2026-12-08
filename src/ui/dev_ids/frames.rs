//! Frames: the board, its slots and pieces, the timeline card and the gallery; see the parent
//! module for the rules.

/// The board, its Back, "Ask agents to fill in" and its version history.
pub const FRAME_BOARD: &str = "frame-board";
pub const FRAME_BACK: &str = "frame-back";
pub const FRAME_ASK: &str = "frame-ask";
pub const FRAME_HISTORY: &str = "frame-history";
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
/// Perspectives: `frame-lane:<region>`, one lane per hat or side.
pub const FRAME_LANE: &str = "frame-lane";
/// Tables: the table, `frame-cell:<row>-<col>` with its `frame-cell-write:` and `frame-cell-ask:`.
pub const FRAME_TABLE: &str = "frame-table";
pub const FRAME_CELL: &str = "frame-cell";
pub const FRAME_CELL_WRITE: &str = "frame-cell-write";
pub const FRAME_CELL_ASK: &str = "frame-cell-ask";
/// Decision matrix: `frame-score-down:<row>-<col>` / `-up:`, `frame-weight-down:<col>` / `-up:`
/// and `frame-total:<row>` (the winner's marked).
pub const FRAME_SCORE_DOWN: &str = "frame-score-down";
pub const FRAME_SCORE_UP: &str = "frame-score-up";
pub const FRAME_WEIGHT_DOWN: &str = "frame-weight-down";
pub const FRAME_WEIGHT_UP: &str = "frame-weight-up";
pub const FRAME_TOTAL: &str = "frame-total";
/// Zwicky box: `frame-pick:<post>` on a value, the combination bar and its Save.
pub const FRAME_PICK: &str = "frame-pick";
pub const FRAME_COMBINATION: &str = "frame-combination";
pub const FRAME_COMBINATION_SAVE: &str = "frame-combination-save";
/// A step of a step-flow board (suffixed with its region key) and the "you are here" mark.
pub const FRAME_STEP: &str = "frame-step";
pub const FRAME_STEP_HERE: &str = "frame-step-here";
/// The Frames screen (a place of the Think workspace), its list, `frames-row:<post>` per frame
/// and its New frame button.
pub const FRAMES_SCREEN: &str = "frames-screen";
pub const FRAMES_LIST: &str = "frames-list";
pub const FRAMES_ROW: &str = "frames-row";
pub const FRAMES_NEW: &str = "frames-new";
