//! [`TourOverlay`]: the dialog. The art changes with the step on a tinted backdrop, the text
//! under it keeps its height, and Tab stays inside while it is open.

use super::connect::{connect_panel, ConnectActions};
use super::name::name_panel;
use super::steps::{step_after, TourStep, TourView, CONNECT_STEP, NAME_STEP};
use crate::theme::{Gradient, ThemeTokens};
use crate::ui::atoms::ElevationExt;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::motion::{scale_in, MotionExt, Speed};
use gpui_kit::base::FocusTrapElement;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

const BACKDROP_ID: &str = "onboarding-backdrop";
const TRAP_ID: &str = "onboarding-trap";
const DIALOG_ID: &str = dev_ids::ONBOARDING;
const ENTER_ID: &str = "onboarding-enter";
/// The art of a step with a panel (connect, name) is this share of the others', leaving room.
const CONNECT_ART_SCALE: f32 = 0.6;

/// What the tour asks its owner to do.
#[derive(Clone)]
pub struct TourActions {
    /// Shows the step at an index.
    pub on_step: Rc<dyn Fn(usize, &mut Window, &mut App)>,
    /// Ends the tour and opens the Agent Forge.
    pub on_start: Rc<dyn Fn(&mut Window, &mut App)>,
    /// Ends the tour (skipped, or finished without a thinker).
    pub on_end: Rc<dyn Fn(&mut Window, &mut App)>,
    /// The "Connect a model" step's buttons and switch.
    pub connect: ConnectActions,
}

/// The tour at one step.
#[derive(IntoElement)]
pub struct TourOverlay {
    pub(super) theme: ThemeTokens,
    pub(super) view: TourView,
    focus: FocusHandle,
    pub(super) actions: TourActions,
}

impl TourOverlay {
    pub fn new(theme: &ThemeTokens, view: TourView, focus: FocusHandle, actions: TourActions) -> Self {
        let step = view.step.min(view.steps.len().saturating_sub(1));
        Self { theme: theme.clone(), view: TourView { step, ..view }, focus, actions }
    }

    pub(super) fn is_last(&self) -> bool {
        self.view.step + 1 == self.view.steps.len()
    }

    fn art(&self, step: TourStep) -> Div {
        let theme = &self.theme;
        let scale = if matches!(step.key, CONNECT_STEP | NAME_STEP) { CONNECT_ART_SCALE } else { 1.0 }; // room for the panel under it
        let art = step.art.illustration(theme.guide_tour_art_height * scale);
        div().w_full().flex().justify_center().py(theme.section_gap).rounded_t(theme.radius_xl).bg(theme.gradient(Gradient::Backdrop)).child(scale_in(step.key, art, Speed::Slow))
    }

    fn text(&self, step: TourStep) -> AnyElement {
        let theme = &self.theme;
        div()
            .w_full()
            .min_h(theme.guide_tour_text_height)
            .px(theme.panel_padding)
            .flex()
            .flex_col()
            .items_center()
            .gap(theme.spacing_sm)
            .text_center()
            .child(div().font_family(theme.font_family_display.clone()).text_size(theme.font_size_xl).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(step.title()))
            .child(div().max_w(theme.reader_measure_narrow_width).text_size(theme.font_size_base).line_height(relative(theme.line_height_body)).text_color(theme.text_secondary).child(step.body()))
            .children((step.key == CONNECT_STEP).then(|| connect_panel(&self.view.connect, &self.actions.connect, theme)))
            .children(self.view.name.as_ref().filter(|_| step.key == NAME_STEP).map(|name| name_panel(name, theme)))
            .slide_up(step.key, theme)
            .into_any_element()
    }

    /// Arrows move between steps (not while the name fields take typing), Enter goes on (a
    /// focused button keeps its own Enter), Escape ends the tour.
    fn on_key(&self) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
        let (step, last, actions, len) = (self.view.step, self.is_last(), self.actions.clone(), self.view.steps.len());
        let typing = self.view.steps[step].key == NAME_STEP;
        move |event, window, cx| {
            match event.keystroke.key.as_str() {
                "escape" => (actions.on_end)(window, cx),
                "left" | "right" if typing => return,
                "left" => (actions.on_step)(step_after(step, -1, len), window, cx),
                "enter" if last => (actions.on_start)(window, cx),
                "right" | "enter" => (actions.on_step)(step_after(step, 1, len), window, cx),
                _ => return,
            }
            cx.stop_propagation();
        }
    }

    fn dialog(&self) -> AnyElement {
        let (theme, step) = (&self.theme, self.view.steps[self.view.step]);
        let position = t!("onboarding.position", step = self.view.step + 1, total = self.view.steps.len()).to_string();
        div()
            .dev_id(DIALOG_ID)
            .role(Role::Dialog)
            .aria_label(format!("{} {}", step.title(), step.body()))
            .aria_description(position)
            .w(theme.guide_tour_width)
            .max_w_full()
            .max_h_full()
            .flex()
            .flex_col()
            .gap(theme.section_gap)
            .pb(theme.panel_padding)
            .rounded(theme.radius_xl)
            .overflow_hidden()
            .bg(theme.bg_elevated)
            .border(theme.border_width_hairline)
            .border_color(theme.border)
            .elevation_shadow(theme)
            .child(self.art(step))
            .child(self.text(step))
            .child(self.footer())
            .slide_up(ENTER_ID, theme)
            .into_any_element()
    }
}

impl RenderOnce for TourOverlay {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id(BACKDROP_ID)
            .absolute()
            .inset_0()
            .occlude()
            .p(self.theme.settings_modal_inset)
            .bg(self.theme.bg_scrim)
            .flex()
            .items_center()
            .justify_center()
            .on_key_down(self.on_key())
            .child(self.dialog())
            .focus_trap(TRAP_ID, &self.focus)
    }
}
