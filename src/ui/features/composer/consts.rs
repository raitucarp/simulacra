//! Named literals (element ids, fallbacks, text snippets) used by the composers.

/// Avatar initial shown by the inline composer when no profile is active.
pub(super) const INLINE_FALLBACK_INITIAL: &str = "Y";
/// Avatar initial shown by the composer modal when no profile is active.
pub(super) const MODAL_FALLBACK_INITIAL: &str = "U";
/// Handle shown by the composer modal when no profile is active.
pub(super) const MODAL_FALLBACK_HANDLE: &str = "@user";

/// Token inserted at the cursor by the "insert link" button (opens a `[[post_id]]` wikilink).
pub(super) const WIKILINK_OPEN_TOKEN: &str = "[[";
/// Token inserted at the cursor by the "insert tag" buttons (the hashtag sigil).
pub(super) const HASHTAG_TOKEN: &str = "#";


/// Quote characters stripped from a manually typed image path.
pub(super) const PATH_QUOTE_DOUBLE: char = '"';
pub(super) const PATH_QUOTE_SINGLE: char = '\'';

// Inline composer element ids.
pub(super) const INSERT_LINK_BTN_ID: &str = "insert-link-btn";
pub(super) const INSERT_TAG_BTN_ID: &str = "insert-tag-btn";
pub(super) const SUBMIT_POST_BTN_ID: &str = "submit-post-btn";
pub(super) const INLINE_TEXTAREA_WRAPPER_ID: &str = "composer-textarea-wrapper";

// Composer modal element ids.
pub(super) const MODAL_BACKDROP_ID: &str = crate::ui::dev_ids::COMPOSER_BACKDROP;
pub(super) const MODAL_DIALOG_ID: &str = crate::ui::dev_ids::COMPOSER;
/// The writing window's own key context (U-27): the main window's shortcuts stay out of it.
pub const COMPOSER_KEY_CONTEXT: &str = "Composer";
/// The element that keeps Tab inside the writing window (U-27).
pub(super) const MODAL_TRAP_ID: &str = "composer-trap";
pub(super) const MODAL_CANCEL_BTN_ID: &str = crate::ui::dev_ids::COMPOSER_CANCEL;
pub(super) const MODAL_TEXTAREA_WRAPPER_ID: &str = "modal-composer-textarea-wrapper";
pub(super) const MODAL_CLEAR_LINK_BTN_ID: &str = "modal-clear-link-btn";
pub(super) const MODAL_IMAGE_INPUT_ROW_ID: &str = "modal-image-input-row";
pub(super) const MODAL_BROWSE_IMAGE_BTN_ID: &str = "modal-browse-image-btn";
pub(super) const MODAL_CLEAR_IMAGE_INPUT_BTN_ID: &str = "modal-clear-image-input-btn";
pub(super) const MODAL_IMAGE_PREVIEW_CARD_ID: &str = "modal-image-preview-card";
pub(super) const MODAL_CLEAR_IMAGE_BTN_ID: &str = "modal-clear-image-btn";
pub(super) const MODAL_PICK_IMAGE_BTN_ID: &str = "modal-pick-image-btn";
pub(super) const MODAL_TOGGLE_IMAGE_INPUT_BTN_ID: &str = "modal-toggle-image-input-btn";
pub(super) const MODAL_TOGGLE_LINK_BTN_ID: &str = "modal-toggle-link-btn";
pub(super) const MODAL_TAG_BTN_ID: &str = "modal-tag-btn";
pub(super) const MODAL_IMAGE_IDEAS_BTN_ID: &str = "modal-image-ideas-btn";
pub(super) const MODAL_MORE_BTN_ID: &str = crate::ui::dev_ids::COMPOSER_MORE;
pub(super) const MODAL_SUBMIT_POST_BTN_ID: &str = "modal-submit-post-btn";
pub(super) const MODAL_THREAD_SCROLL_ID: &str = crate::ui::dev_ids::COMPOSER_THREAD;
pub(super) const MODAL_ADD_DRAFT_BTN_ID: &str = "modal-add-draft-btn";
pub(super) const MODAL_SPLIT_DRAFT_BTN_ID: &str = "modal-split-draft-btn";
pub(super) const MODAL_REMOVE_DRAFT_BTN_ID: &str = "modal-remove-draft-btn";

/// Auto-grow row range `(min, max)` of the modal draft text area.
pub(super) const MODAL_COMPOSER_ROWS: (usize, usize) = (2, 8);
/// Placeholder of the modal link input.
pub(super) const MODAL_LINK_PLACEHOLDER: &str = "https://...";
/// Element id of a file chip's remove button in the composer (L12), keyed by its index.
pub(super) const MODAL_FILE_CHIP_ID: &str = "modal-file-chip";
