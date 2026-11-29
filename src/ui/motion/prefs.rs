//! Reduced motion: Settings › Appearance › Reduce motion, or the operating system's own.

use gpui_kit::base::{set_reduce_motion_preference, ReduceMotionPreference};
use gpui_kit::App;

/// Applies the preference: on, motion is reduced whatever the system says; off, the system
/// decides (motion plays where it has no such setting).
pub fn apply_reduced_motion(reduced: bool, cx: &mut App) {
    if reduced {
        return set_reduce_motion_preference(ReduceMotionPreference::Reduce, cx);
    }
    // Allow first, so turning it off brings motion back where the system has no setting.
    set_reduce_motion_preference(ReduceMotionPreference::Allow, cx);
    set_reduce_motion_preference(ReduceMotionPreference::System, cx);
}
