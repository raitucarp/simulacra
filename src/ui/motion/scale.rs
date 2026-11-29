//! Scaling in. gpui has no transform for an element subtree, so only things that know their
//! own size scale: illustrations (drawn from the raster of their full size).

use super::easing::settle;
use super::tokens::Speed;
use gpui_kit::{div, Animation, AnimationElement, AnimationExt, Div, ElementId, IntoElement, ParentElement, Pixels, Size, Styled};

/// Size an art starts from.
const FROM: f32 = 0.86;

/// Something drawn at a share of its own size.
pub trait Scalable: IntoElement + Clone + 'static {
    /// The size at scale 1.
    fn full_size(&self) -> Size<Pixels>;
    /// The same at `scale`.
    fn scaled(self, scale: f32) -> Self;
}

/// `art` growing to its full size while it fades in; the space it takes never changes.
pub fn scale_in(id: impl Into<ElementId>, art: impl Scalable, speed: Speed) -> AnimationElement<Div> {
    let size = art.full_size();
    let frame = div().flex_none().w(size.width).h(size.height).flex().items_center().justify_center();
    frame.with_animation(id, Animation::new(speed.duration()).with_easing(settle), move |frame, t| frame.opacity(t).child(art.clone().scaled(FROM + (1.0 - FROM) * t)))
}
