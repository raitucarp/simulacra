//! Work in progress: a breathing element, and a placeholder bar a light sweeps over. Both
//! repeat at a low frame rate and stand still (fully visible) with reduced motion.

use super::easing::breath;
use super::tokens::Speed;
use crate::theme::{Gradient, ThemeTokens};
use gpui_kit::{div, ease_in_out, relative, Animation, AnimationElement, AnimationExt, Div, ElementId, IntoElement, ParentElement, Styled};

/// Redraws per second of a loop.
const LOOP_FPS: f32 = 30.0;
/// How much a pulse fades at its faintest.
const PULSE_DEPTH: f32 = 0.45;
/// Share of the bar the sweeping light covers.
const SWEEP: f32 = 0.4;
/// Loops of the celebrate duration per cycle.
const CYCLE: u32 = 2;

fn cycle() -> Animation {
    Animation::new(Speed::Celebrate.duration() * CYCLE).repeat().with_max_fps(LOOP_FPS)
}

/// Pulsing, for any styled element.
pub trait PulseExt: Styled + IntoElement + Sized + 'static {
    /// Breathes between its full and a fainter opacity: something is going on.
    fn pulse(self, id: impl Into<ElementId>) -> AnimationElement<Self> {
        self.with_animation(id, cycle().with_easing(breath), |el, t| el.opacity(1.0 - PULSE_DEPTH * t))
    }
}

impl<E: Styled + IntoElement + 'static> PulseExt for E {}

/// A thin placeholder bar with a light sweeping over it.
pub fn shimmer(id: impl Into<ElementId>, theme: &ThemeTokens) -> Div {
    let light = div().absolute().top_0().bottom_0().w(relative(SWEEP)).rounded(theme.radius_full).bg(theme.gradient(Gradient::Brand));
    let light = light.with_animation(id, cycle().with_easing(ease_in_out), |light, t| light.left(relative(t * (1.0 + SWEEP) - SWEEP)));
    div().relative().w(theme.splash_progress_width).max_w_full().h(theme.splash_progress_height).rounded(theme.radius_full).overflow_hidden().bg(theme.border).child(light)
}
