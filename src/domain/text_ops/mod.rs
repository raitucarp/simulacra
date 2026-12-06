//! Text operators (the Text studio): pure, gpui-free tools that reshape the text of a post,
//! drawn from stylistics and cognitive poetics.
//!
//! - [`TextOp`]: one operator: a stable key, an icon key, an art key, typed [`ParamSpec`]s and
//!   `apply(&Text, &Params)`. Deterministic operators answer at once; AI operators
//!   ([`TextOp::is_ai`]) answer [`OpError::NeedsAgent`] and give the [`TextOp::prompt`] an agent
//!   runs instead (the shell sends it through the generation queue).
//! - [`registry`]: every operator, grouped by [`Family`].
//! - [`ModifierStack`] and [`run_stack`]: a non-destructive stack applied in order; an AI stage
//!   reads its answer from the cache by [`input_hash`] or waits for one.
//! - [`TextStudio`]: what a post keeps in its extras: the stack, edits to its text world and
//!   the cached agent answers.
//! - [`lens`]: read-only readings (lighting, overlays, camera, material, the text world).

mod ai;
mod catalog;
mod family;
mod hash;
pub mod lens;
mod op;
mod ops;
mod params;
mod registry;
mod run;
mod stack;
mod studio;
mod text;
pub mod words;

pub use ai::{clean_answer, AiOp};
pub use family::Family;
pub use hash::input_hash;
pub use op::{OpError, OpResult, TextOp};
pub use params::{ParamKind, ParamSpec, ParamValue, Params};
pub use registry::{by_family, get, registry};
pub use run::{run_stack, Stage, StageStatus, StackRun};
pub use stack::{Modifier, ModifierStack};
pub use studio::{CachedText, TextStudio, MAX_CACHED};
pub use text::Text;
/// The word diff the studio shows under each modifier (shared with version history).
pub use crate::domain::data::history::{word_diff, DiffOp};

#[cfg(test)]
mod tests;
