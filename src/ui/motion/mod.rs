//! The motion system: one set of durations, easings and springs, and the few entrances the
//! app uses. Everything is built on gpui's `with_animation` / `with_spring`, which render the
//! final state at once while `cx.reduce_motion()` is set, so nothing here checks it again;
//! [`apply_reduced_motion`] puts the Settings choice (and the operating system's) in it.
//!
//! - `tokens`: [`Speed`] durations, [`Spring`] presets, the stagger of lists.
//! - `easing`: the curves.
//! - `enter`: [`MotionExt`], the entrances (`fade_in`, `slide_up`, `slide_in`, `stagger_in`).
//! - `scale`: [`scale_in`], for art (gpui cannot scale an element subtree).
//! - `loops`: `pulse` and [`shimmer`], for work in progress.
//! - `lift`: [`HoverLift`], cards that rise a little under the pointer.
//! - `share`: [`spring_share`], progress that springs to its new value.
//!
//! Common transitions take at most 250 ms and never delay input: an entering element is laid
//! out and clickable from its first frame.

mod easing;
mod enter;
mod lift;
mod loops;
mod prefs;
mod scale;
mod share;
mod tokens;

pub use enter::{Edge, MotionExt};
pub use lift::HoverLift;
pub use loops::{shimmer, PulseExt};
pub use prefs::apply_reduced_motion;
pub use scale::{scale_in, Scalable};
pub use share::spring_share;
pub use tokens::{stagger_delay, Speed, Spring, MAX_COMMON, MAX_STAGGERED};

#[cfg(test)]
mod tests;
