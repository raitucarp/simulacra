//! The Pomodoro tab: the period's scene and clock, its controls, the dots of the set, what it
//! works on, and today's trees.

use super::super::clock::PomodoroClock;
use super::super::events::JourneyAction;
use super::super::panel::JourneyPanel;
use super::super::text::{stage_name, tr};
use crate::domain::journal::focus::Phase;
use crate::domain::journey::pomodoro::Pomodoro;
use crate::theme::Gradient;
use crate::ui::components::{choice_chip, progress_line, DevId};
use crate::ui::dev_ids;
use crate::ui::features::journal::render::common::{block_title, caption, control_row, ghost_button, primary_button, surface};
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{Illustration, JourneyArt};
use crate::ui::responsive::LayoutClass;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;

const LINK_ID: &str = "journey-pomodoro-link";

impl JourneyPanel {
    pub(super) fn render_pomodoro(&self, class: LayoutClass, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let settings = ghost_button(dev_ids::JOURNEY_SETTINGS, LucideIcon::Settings, tr("journey.pomodoro.settings")).on_click(cx.listener(|_, _, _, cx| cx.emit(JourneyAction::OpenSettings)));
        div()
            .dev_id(dev_ids::JOURNEY_POMODORO)
            .w_full()
            .flex()
            .flex_col()
            .gap(theme.section_gap)
            .child(self.clock_card(class, cx))
            .child(self.link_card(cx))
            .child(self.today_trees())
            .child(control_row(theme).child(settings))
    }

    fn clock_card(&self, class: LayoutClass, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let clock = self.clock.read(cx);
        let cycle = clock.cycle;
        let slept = cycle.timer.is_some_and(|timer| timer.phase == Phase::Paused { suspended: true });
        let time = div().font_family(theme.font_family_mono.clone()).text_size(theme.journey_clock_text).line_height(theme.journey_clock_text).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(clock.time_text());
        surface(theme)
            .items_center()
            .when(!class.is_compact(), |card| card.child(Illustration::journey(JourneyArt::Pomodoro(cycle.stage)).width(theme.journey_stage_art)))
            .child(div().text_size(theme.font_size_md).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(stage_name(cycle.stage)))
            .child(time)
            .child(progress_line("journey-pomodoro-clock", clock.progress(), if cycle.stage.is_break() { Gradient::Brand } else { Gradient::Success }, theme))
            .child(self.round_dots(&cycle))
            .when(slept, |card| card.child(caption(tr("journey.pomodoro.slept"), theme)))
            .child(self.clock_buttons(&cycle, cx))
            .child(caption(tr("journey.pomodoro.hint"), theme))
    }

    /// One dot per work period of the set, the completed ones filled.
    fn round_dots(&self, cycle: &Pomodoro) -> Div {
        let theme = &self.theme;
        let dots = (0..cycle.plan.rounds).map(|round| {
            let filled = round < cycle.done;
            div().size(theme.journey_round_dot).rounded(theme.radius_full).border(theme.border_width_hairline).border_color(theme.accent_success).when(filled, |dot| dot.bg(theme.accent_success))
        });
        let text = t!("journey.pomodoro.round", done = cycle.done, rounds = cycle.plan.rounds).to_string();
        div().flex().items_center().gap(theme.spacing_xs).children(dots).child(caption(text, theme))
    }

    /// Start, pause or resume; void a work period; skip a break.
    fn clock_buttons(&self, cycle: &Pomodoro, cx: &mut Context<Self>) -> Div {
        let (icon, label) = match (cycle.is_running(), cycle.is_under_way()) {
            (true, _) => (LucideIcon::Pause, "journey.pomodoro.pause"),
            (false, true) => (LucideIcon::Play, "journey.pomodoro.resume"),
            (false, false) => (LucideIcon::Play, "journey.pomodoro.start"),
        };
        let toggle = primary_button(dev_ids::POMODORO_TOGGLE, icon, tr(label));
        let void = ghost_button(dev_ids::POMODORO_VOID, LucideIcon::CircleStop, tr("journey.pomodoro.void"));
        let skip = ghost_button(dev_ids::POMODORO_SKIP, LucideIcon::ArrowRight, tr("journey.pomodoro.skip"));
        control_row(&self.theme)
            .justify_center()
            .child(self.clock_button(toggle, PomodoroClock::toggle, cx))
            .when(cycle.is_under_way() && !cycle.stage.is_break(), |row| row.child(self.clock_button(void, PomodoroClock::void, cx)))
            .when(cycle.stage.is_break(), |row| row.child(self.clock_button(skip, PomodoroClock::skip_break, cx)))
    }

    /// `button` running `act` on the clock.
    fn clock_button(&self, button: Button, act: fn(&mut PomodoroClock, &mut Context<PomodoroClock>), cx: &mut Context<Self>) -> Button {
        button.on_click(cx.listener(move |panel, _, _, cx| panel.clock.update(cx, act)))
    }

    /// What the Pomodoro works on: nothing, the open thought, an open task, a goal.
    fn link_card(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let current = self.clock.read(cx).link.clone();
        let none = (None, tr("journey.pomodoro.link_none"));
        let offered = self.data.link_choices.iter().map(|choice| (Some(choice.link.clone()), choice.label.clone()));
        let chips = std::iter::once(none).chain(offered).enumerate().map(|(i, (link, label))| {
            let active = link == current;
            choice_chip((LINK_ID, i), &label, active, theme, self.listen(move |panel, cx| {
                let link = link.clone();
                panel.clock.update(cx, |clock, cx| clock.set_link(link, cx));
                cx.notify();
            }))
        });
        surface(theme).child(block_title(LucideIcon::Link2, theme.accent_brand, tr("journey.pomodoro.link"), theme)).child(control_row(theme).children(chips))
    }

    /// Today's trees.
    fn today_trees(&self) -> Div {
        let theme = &self.theme;
        let trees: Vec<AnyElement> = self.trees_on(self.data.today);
        let empty = trees.is_empty();
        surface(theme)
            .child(block_title(LucideIcon::Sprout, theme.accent_success, tr("journey.pomodoro.today"), theme))
            .when(empty, |card| card.child(caption(tr("journey.pomodoro.today_none"), theme)))
            .when(!empty, |card| card.child(div().w_full().flex().flex_wrap().gap(theme.spacing_xs).children(trees)))
    }
}
