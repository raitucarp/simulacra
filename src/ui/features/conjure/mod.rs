//! Agent from a description: a compact sheet where a prompt (with illustrated example chips,
//! "how surprising" and "how detailed", and posts to react to) becomes a previewed agent,
//! or a panel of complementary ones; tweak chips regenerate only what they affect, and the
//! result is created at once or opened in the Forge. The shell owns the state and runs the
//! requests; this module only renders and reports [`ConjureEvent`]s. The logic is pure
//! (`state::forge::conjure`).

mod knobs;
mod labels;
mod model;
mod panel_row;
mod preview;
mod preview_pane;
mod prompt_pane;
mod sheet;
mod states;
mod tweaks;

pub use labels::{example_prompt, tr};
pub use model::{ConjureEvent, ConjureMode, ConjureSheet, ConjureStatus, Inspiration};
pub use sheet::{render_conjure_sheet, ConjureAction, ConjureInputs};
