//! The run bar over the bench: back to the gallery, the graph's title, where the run stands
//! (or why a link was refused), Stop while agents are asked, Ask agents with the count waiting,
//! Write outputs with the count ready, and the zoom controls.

use crate::ui::components::NamedButton;
use super::labels::tr;
use super::panel::{AlchemyPanel, RunState};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;

/// How much one press of a zoom button zooms.
const ZOOM_STEP: f32 = 1.25;

impl AlchemyPanel {
    fn zoom_by(&mut self, factor: f32, cx: &mut Context<Self>) {
        let Some(frame) = self.frame() else { return };
        let centre = (frame.x + frame.width / 2.0, frame.y + frame.height / 2.0);
        self.view.zoom_at(&frame, super::geometry::fit(&frame), centre, factor);
        cx.notify();
    }

    fn status(&self) -> Option<(String, bool)> {
        if let Some(notice) = &self.notice {
            return Some((notice.clone(), true));
        }
        let waiting = self.evaluation.pending().len();
        let text = match self.run {
            RunState::Asking { asked, answered } if answered < asked => t!("alchemy.run.asking", answered = answered, asked = asked).to_string(),
            RunState::Wrote(count) => t!("alchemy.run.wrote", count = count).to_string(),
            _ if self.failed_count() > 0 => return Some((t!("alchemy.run.failed", count = self.failed_count()).to_string(), true)),
            _ if waiting > 0 => t!("alchemy.run.waiting", count = waiting).to_string(),
            _ => return None,
        };
        Some((text, false))
    }

    fn icon_button(&self, id: &'static str, (icon, label): (LucideIcon, &str), cx: &mut Context<Self>, run: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> Button {
        Button::new(id).ghost().small().icon(Icon::new(icon)).named(rust_i18n::t!(label).to_string()).on_click(cx.listener(move |this, _, _, cx| run(this, cx)))
    }

    /// The bar over the canvas.
    pub(super) fn render_run_bar(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let (waiting, ready) = (self.evaluation.pending().len(), self.evaluation.writings.iter().filter(|w| !w.texts.is_empty()).count());
        let back = Button::new(dev_ids::ALCHEMY_CLOSE).ghost().small().icon(Icon::new(LucideIcon::ArrowLeft)).label(tr("alchemy.run.back")).on_click(cx.listener(|this, _, _, cx| this.close(cx)));
        let asking = matches!(self.run, RunState::Asking { asked, answered } if answered < asked);
        let ask = Button::new(dev_ids::ALCHEMY_RUN).outline().small().icon(Icon::new(LucideIcon::Sparkles)).label(t!("alchemy.run.ask", count = waiting).to_string()).disabled(waiting == 0 || asking).on_click(cx.listener(|this, _, _, cx| this.ask_agents(cx)));
        let stop = asking.then(|| Button::new(dev_ids::ALCHEMY_STOP).outline().small().icon(Icon::new(LucideIcon::CircleStop)).label(tr("alchemy.run.stop")).on_click(cx.listener(|this, _, _, cx| this.stop(cx))));
        let write = Button::new(dev_ids::ALCHEMY_WRITE).primary().small().icon(Icon::new(LucideIcon::FlaskRound)).label(t!("alchemy.run.write", count = ready).to_string()).disabled(ready == 0).on_click(cx.listener(|this, _, _, cx| this.write_outputs(cx)));
        let status = self.status().map(|(text, refused)| div().min_w_0().truncate().text_size(theme.font_size_xs).text_color(if refused { theme.warning_text } else { theme.text_secondary }).child(text));
        let zoom = div()
            .flex()
            .items_center()
            .child(self.icon_button(dev_ids::ALCHEMY_ZOOM_OUT, (LucideIcon::Minus, "a11y.zoom_out"), cx, |this, cx| this.zoom_by(ZOOM_STEP.recip(), cx)))
            .child(div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(format!("{:.0}%", self.view.zoom * 100.0)))
            .child(self.icon_button(dev_ids::ALCHEMY_ZOOM_IN, (LucideIcon::Plus, "a11y.zoom_in"), cx, |this, cx| this.zoom_by(ZOOM_STEP, cx)))
            .child(self.icon_button(dev_ids::ALCHEMY_FIT, (LucideIcon::Maximize2, "a11y.fit"), cx, Self::fit_view));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(theme.spacing_sm)
            .px(theme.spacing_md)
            .py(theme.spacing_xs)
            .border_b(theme.border_width_hairline)
            .border_color(theme.border)
            .bg(theme.bg_card)
            .child(back)
            .child(div().flex_none().font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(self.title.clone()))
            .child(div().flex_1().min_w_0().children(status))
            .child(zoom)
            .children(stop)
            .child(ask)
            .child(write)
    }
}
