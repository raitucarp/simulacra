//! [`HoverLift`]: a card that rises a little while the pointer is over it. The space that
//! listens for the pointer stays still, so a pointer on the card's edge never makes it bob.

use super::tokens::Spring;
use crate::theme::ThemeTokens;
use gpui_kit::{
    div, prelude::FluentBuilder, AnimationExt, AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, SpringAnimation, StatefulInteractiveElement, StyleRefinement, Styled,
    Window,
};

/// Positions closer than this (pixels) count as settled.
const EPSILON: f32 = 0.05;
const SPRING_ID: &str = "lift";

/// A child that lifts under the pointer; style it (`.flex_1()`, `.w(…)`) like the child.
#[derive(IntoElement)]
pub struct HoverLift {
    id: ElementId,
    lift: Pixels,
    child: AnyElement,
    style: StyleRefinement,
}

impl HoverLift {
    pub fn new(id: impl Into<ElementId>, child: impl IntoElement, theme: &ThemeTokens) -> Self {
        Self { id: id.into(), lift: theme.spacing_2xs, child: child.into_any_element(), style: StyleRefinement::default() }
    }
}

impl Styled for HoverLift {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for HoverLift {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hovered = window.use_keyed_state(self.id.clone(), cx, |_, _| false);
        let (target, style) = (if *hovered.read(cx) { self.lift } else { Pixels::ZERO }, self.style);
        let spring = SpringAnimation::new(Spring::Snappy.config()).to(target).with_epsilon(EPSILON);
        let card = div().size_full().child(self.child).with_spring(SPRING_ID, spring, |card, lift| card.top(-lift));
        div()
            .id(self.id)
            .map(|mut slot| {
                *slot.style() = style;
                slot
            })
            .on_hover(move |inside, _, cx| {
                let inside = *inside;
                hovered.update(cx, |state, cx| {
                    *state = inside;
                    cx.notify();
                });
            })
            .child(card)
    }
}
