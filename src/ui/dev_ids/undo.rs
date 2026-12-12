//! Undo everywhere (U-07, U-09): the Trash sheet and the review's "Undo last answer"; see the
//! parent module for the rules. Canvas Undo and Redo live with the canvas ids.

/// The Trash sheet, `data-trash-restore-<id>` on each item, Empty Trash and Close.
pub const TRASH_SHEET: &str = "data-trash";
pub const TRASH_RESTORE: &str = "data-trash-restore";
pub const TRASH_EMPTY: &str = "data-trash-empty";
pub const TRASH_CLOSE: &str = "data-trash-close";
/// "Undo last answer" in a review session.
pub const REVIEW_UNDO: &str = "review-undo-answer";

/// Every id above (chained to the catalogue by the capture targets).
pub const UNDO_IDS: &[&str] = &[TRASH_SHEET, TRASH_RESTORE, TRASH_EMPTY, TRASH_CLOSE, REVIEW_UNDO];
