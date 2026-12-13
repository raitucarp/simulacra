//! The bottom of the tour: skip, the progress dots, back and next; on the last step, exploring
//! first or creating the first thinker.

use super::overlay::TourOverlay;
use super::steps::step_after;
use crate::theme::Gradient;
use crate::ui::components::observed;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::motion::spring_share;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::*;
use rust_i18n::t;

const START_ID: &str = dev_ids::ONBOARDING_START;
const SKIP_ID: &str = dev_ids::ONBOARDING_SKIP;
const BACK_ID: &str = dev_ids::ONBOARDING_BACK;
const NEXT_ID: &str = dev_ids::ONBOARDING_NEXT;
const DOT_ID: &str = dev_ids::ONBOARDING_DOT;
const DOT_SPRING_ID: &str = "onboarding-dot-spring";
/// How many times its width the current step's dot takes.
const CURRENT_DOT: f32 = 3.0;

fn tr(key: &str) -> String {
    t!(key).to_string()
}

impl TourOverlay {
    /// How far along one is; a dot opens its step (the buttons do the same from the keyboard).
    fn dots(&self) -> Div {
        let theme = &self.theme;
        let width = theme.guide_step_dot_width;
        let dots = (0..self.view.steps.len()).map(|index| {
            let (on_step, reached) = (self.actions.on_step.clone(), index <= self.view.step);
            let dot = div().h(width).rounded(theme.radius_full).bg(if reached { theme.gradient(Gradient::Brand) } else { theme.border_strong.into() });
            let current = if index == self.view.step { 1.0 } else { 0.0 };
            let dot = spring_share((DOT_SPRING_ID, index), current, dot, move |dot, share| dot.w(width * (1.0 + (CURRENT_DOT - 1.0) * share)));
            observed(div().id((DOT_ID, index)).py(theme.spacing_xs).cursor_pointer().on_click(move |_, window, cx| on_step(index, window, cx)).child(dot))
        });
        div().flex().items_center().gap(theme.spacing_xs_plus).children(dots)
    }

    /// Back and next, or the two ways to finish.
    fn forward(&self) -> Div {
        let (theme, step, actions, len) = (&self.theme, self.view.step, self.actions.clone(), self.view.steps.len());
        let row = div().flex().items_center().gap(theme.control_gap);
        let back = (step > 0).then(|| {
            let on_step = actions.on_step.clone();
            Button::new(BACK_ID).ghost().icon(LucideIcon::ArrowLeft).label(tr("onboarding.back")).on_click(move |_, w, cx| on_step(step_after(step, -1, len), w, cx))
        });
        if !self.is_last() {
            let on_step = actions.on_step.clone();
            let next = Button::new(NEXT_ID).primary().icon(LucideIcon::ArrowRight).label(tr("onboarding.next")).on_click(move |_, w, cx| on_step(step_after(step, 1, len), w, cx));
            return row.children(back).child(next);
        }
        let start = actions.on_start.clone();
        row.children(back).child(Button::new(START_ID).primary().icon(LucideIcon::Rocket).label(tr("onboarding.start")).on_click(move |_, w, cx| start(w, cx)))
    }

    /// Skip (or, at the end, explore first) on the left, the dots, then the way forward.
    pub(super) fn footer(&self) -> Div {
        let theme = &self.theme;
        let end = self.actions.on_end.clone();
        let label = if self.is_last() { "onboarding.explore" } else { "onboarding.skip" };
        let skip = Button::new(SKIP_ID).ghost().label(tr(label)).on_click(move |_, w, cx| end(w, cx));
        div()
            .w_full()
            .px(theme.panel_padding)
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(theme.control_gap)
            .child(skip)
            .child(self.dots())
            .child(self.forward())
    }
}
