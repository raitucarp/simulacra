//! The title bar's small timer: the period's icon, what is left, and play / pause. Clicking
//! the time opens the Pomodoro tab.

use crate::ui::components::NamedButton;
use super::super::clock::{ClockEvent, PomodoroClock};
use super::super::text::{stage_name, tr};
use crate::ui::components::{observed, DevId};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

const TIME_ID: &str = "title-bar-pomodoro-time";

impl Render for PomodoroClock {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.clone();
        let cycle = self.cycle;
        let colour = if cycle.stage.is_break() { theme.info } else { theme.accent_success };
        let (icon, label) = if cycle.is_running() { (LucideIcon::Pause, "journey.pomodoro.pause") } else { (LucideIcon::Play, "journey.pomodoro.start") };
        let tip = stage_name(cycle.stage);
        let time = div()
            .id(TIME_ID)
            .flex()
            .items_center()
            .gap(theme.spacing_2xs)
            .cursor_pointer()
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(ClockEvent::Open)))
            .child(Icon::new(LucideIcon::Timer).size(theme.icon_size_sm).text_color(colour))
            .child(div().font_family(theme.font_family_mono.clone()).text_size(theme.font_size_xs).text_color(theme.text_primary).child(self.time_text()));
        let toggle = Button::new(dev_ids::TITLE_BAR_POMODORO_TOGGLE).ghost().compact().small().icon(Icon::new(icon)).named(tr(label)).on_click(cx.listener(|clock, _, _, cx| clock.toggle(cx)));
        div()
            .dev_id(dev_ids::TITLE_BAR_POMODORO)
            .flex()
            .flex_none()
            .items_center()
            .gap(theme.spacing_2xs)
            .mr(theme.spacing_sm)
            .px(theme.spacing_sm)
            .rounded(theme.radius_full)
            .border(theme.border_width_hairline)
            .border_color(theme.border)
            .child(observed(time))
            .child(toggle)
    }
}
