//! The curves: quick to start and slow to settle, the same after a delay, and a breath that
//! starts and ends at rest (so reduced motion, which shows a loop's start, shows it whole).

use std::f32::consts::TAU;
use std::time::Duration;

/// Cubic ease-out: things arriving.
pub(super) fn settle(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// [`settle`] over what is left of `total` after `delay` (0 until then).
pub(super) fn settle_after(delay: Duration, total: Duration) -> impl Fn(f32) -> f32 {
    let start = if total.is_zero() { 0.0 } else { delay.as_secs_f32() / total.as_secs_f32() };
    move |t| if t <= start { 0.0 } else { settle((t - start) / (1.0 - start)) }
}

/// 0 at both ends of a loop, 1 in its middle.
pub(super) fn breath(t: f32) -> f32 {
    (1.0 - (t * TAU).cos()) / 2.0
}
