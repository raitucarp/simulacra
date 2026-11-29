//! Progress that springs to its new value instead of jumping.

use super::tokens::Spring;
use gpui_kit::{AnimationExt, ElementId, IntoElement, SpringAnimation, SpringAnimationElement};

/// Shares closer than this count as settled.
const EPSILON: f32 = 0.002;

/// `element` drawn at `share` (0–1), which springs on from the share it last showed.
pub fn spring_share<E: IntoElement + 'static>(id: impl Into<ElementId>, share: f32, element: E, draw: impl FnOnce(E, f32) -> E + 'static) -> SpringAnimationElement<E> {
    let share = if share.is_finite() { share.clamp(0.0, 1.0) } else { 0.0 };
    let spring = SpringAnimation::new(Spring::Gentle.config()).to(share).with_epsilon(EPSILON);
    element.with_spring(id, spring, move |element, at| draw(element, at.clamp(0.0, 1.0)))
}
