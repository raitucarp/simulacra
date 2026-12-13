//! Reusable, theme-token-driven UI components shared across features.
//!
//! Every component is a plain function (optionally taking a small spec struct) that returns
//! a `Div` / `Stateful<Div>`, so callers can keep chaining layout modifiers. `image_picker`
//! wraps the native image file dialog used by several features; `document_picker` does the same
//! for plain-text vault documents.

pub mod art_action; // P18: the next step of an empty state
pub mod art_state;
pub mod autonomy_notice; // U-21: autonomous posting is off, with a switch in place
pub mod badge;
pub mod chip;
pub mod dev_id; // WS1: stable ids for the developer API
pub mod focus_tip; // U-25: a control's name as a tooltip on keyboard focus
pub mod focus_return; // U-27: focus goes back to what opened an overlay
pub mod document_picker;
pub mod hero; // gradients: page header bands and illustration backdrops
pub mod hover_row;
pub mod icon_button; // U-25: named, tooltipped, 24 px icon-only buttons
pub mod image_picker;
pub mod ink_figure; // N12: painting a drawing
pub mod keyboard_stop; // U-24: tab stop, focus ring and Enter / Space for custom controls
pub mod measured_width;
pub mod persisted_split;
pub mod profile_avatar; // hover card and click on every avatar of another profile
pub mod progress_line;
pub mod reorder; // P15: Move up / Move down and Alt+↑ / Alt+↓ in ordered lists
pub mod restore_bar; // U-02: "Unsent reply · Restore · Discard"
pub mod autosaver; // U-02: the draft autosave clock
pub mod segmented;
pub mod status_dot;
pub mod stepper;
pub mod truncated; // U-43: one-line user content with its full text on hover

pub use art_action::ArtAction;
pub use art_state::{art_note, art_state, ArtState};
pub use autonomy_notice::autonomy_off_notice;
pub use badge::{meta_badge, mono_tag, BadgeColors};
pub use chip::{chip_row, choice_chip};
pub use dev_id::{observed, DevId};
pub use focus_tip::{focus_tip, FocusTip};
pub use focus_return::FocusReturn;
pub use document_picker::{
    pick_document_path, read_document_file, DocumentImportError, MAX_DOCUMENT_KB,
};
pub use hero::{art_backdrop, hero_band};
pub use hover_row::selectable_row;
pub use icon_button::{icon_button, tipped_icon_button, NamedButton};
pub use keyboard_stop::{Activate, KeyboardStop};
pub use image_picker::{pick_image_path, pick_image_paths};
pub use measured_width::measured_width;
pub use persisted_split::{persisted_h_resizable, persisted_v_resizable, PersistedSplit, SplitPane};
pub use profile_avatar::{profile_avatar, profile_link, profile_name_link, profile_ref, OpenProfile};
pub use progress_line::progress_line;
pub use reorder::{move_buttons, MoveRow, MoveTargets, ReorderRow, RowMenu};
pub use restore_bar::{restore_bar, RestoreAction, RestoreBar};
pub use autosaver::Autosaver;
pub use segmented::{segment_pill, segmented_track, Segment};
pub use status_dot::{status_dot, status_glyph};
pub use stepper::mini_step_button;
pub use truncated::truncated;
