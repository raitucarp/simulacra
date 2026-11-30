//! Entrances: an element fades, and moves the last few pixels into its place.

use super::easing::{settle, settle_after};
use super::tokens::{stagger_delay, Speed};
use crate::theme::ThemeTokens;
use gpui_kit::{Animation, AnimationElement, AnimationExt, ElementId, IntoElement, Styled};

/// The edge a sheet comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
}

fn entrance(speed: Speed) -> Animation {
    Animation::new(speed.duration()).with_easing(settle)
}

/// Entrances for any styled element. The animation plays when `id` is first rendered under its
/// parent: key it by what is shown (the tab, the card) to replay it on a change. Elements that
/// set their own `top` / `left` / `right` inset use [`MotionExt::fade_in`].
pub trait MotionExt: Styled + IntoElement + Sized + 'static {
    /// Fades in.
    fn fade_in(self, id: impl Into<ElementId>, speed: Speed) -> AnimationElement<Self> {
        self.with_animation(id, entrance(speed), |el, t| el.opacity(t))
    }

    /// Fades in while rising into place: screens, dialogs, cards.
    fn slide_up(self, id: impl Into<ElementId>, theme: &ThemeTokens) -> AnimationElement<Self> {
        let rise = theme.spacing_sm;
        self.with_animation(id, entrance(Speed::Base), move |el, t| el.opacity(t).top(rise * (1.0 - t)))
    }

    /// Slides in from `edge`: sheets and drawers (placed from that edge).
    fn slide_in(self, id: impl Into<ElementId>, edge: Edge, theme: &ThemeTokens) -> AnimationElement<Self> {
        let travel = theme.spacing_2xl;
        self.with_animation(id, entrance(Speed::Slow), move |el, t| {
            let offset = travel * (t - 1.0);
            match edge {
                Edge::Left => el.opacity(t).left(offset),
                Edge::Right => el.opacity(t).right(offset),
            }
        })
    }

    /// Enters as item `index` of a list, a moment after the one before it.
    fn stagger_in(self, id: impl Into<ElementId>, index: usize, theme: &ThemeTokens) -> AnimationElement<Self> {
        let (delay, rise) = (stagger_delay(index), theme.spacing_xs);
        let total = delay + Speed::Fast.duration();
        let animation = Animation::new(total).with_easing(settle_after(delay, total));
        self.with_animation(id, animation, move |el, t| el.opacity(t).top(rise * (1.0 - t)))
    }
}

impl<E: Styled + IntoElement + 'static> MotionExt for E {}
