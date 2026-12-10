//! The Pomodoro in the shell (WS4): a completed work period is kept as a cycle (a tree) and
//! read like any other event; the end of a period rings and says what is next; and what a
//! cycle works on: the open thought, an open to-do, a learning goal.

use super::super::view::AppView;
use crate::domain::journal::{journal_day, RecordId};
use crate::domain::journey::pomodoro::{Ended, PomodoroCycle, PomodoroLink, Stage};
use crate::domain::todo::tasks::TaskFilter;
use crate::domain::PostId;
use crate::state::NavigationTab;
use crate::ui::features::command_palette::excerpt;
use crate::ui::features::journey::data::LinkChoice;
use crate::ui::features::journey::{ClockEvent, JourneyTab, PomodoroClock};
use crate::ui::features::splash::launch::LaunchMode;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;

/// To-dos and goals offered as links, and characters of a link's label.
const LINKED_TASKS: usize = 4;
const LINKED_GOALS: usize = 3;
const LABEL_CHARS: usize = 40;

struct PeriodNotice;

fn moment(ms: i64) -> Timestamp {
    Timestamp::from_millisecond(ms).unwrap_or_else(|_| Timestamp::now())
}

impl AppView {
    pub(in crate::ui::features::shell) fn handle_clock_event(&mut self, _: &Entity<PomodoroClock>, event: &ClockEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.clone() {
            ClockEvent::Ended(ended, link) => {
                if ended.stage == Stage::Work {
                    self.plant_cycle(ended, link);
                }
                self.say_period_ended(ended.stage, window, cx);
            }
            ClockEvent::Open => self.open_journey(Some(JourneyTab::Pomodoro), window, cx),
            ClockEvent::Changed => {}
        }
        cx.notify();
    }

    /// Keeps the completed work period (the next frame reads it as an event).
    fn plant_cycle(&mut self, ended: Ended, link: Option<PomodoroLink>) {
        let ended_at = moment(ended.ended_at);
        let cycle = PomodoroCycle {
            id: RecordId::random(),
            day: journal_day(&crate::time::local(ended_at)),
            started_at: moment(ended.started_at),
            ended_at,
            minutes: ended.minutes,
            link,
        };
        if let Some(db) = self.state.db.as_ref() {
            let _ = db.save_pomodoro_cycle(cycle.clone());
        }
        self.journey.journey.plant(cycle);
    }

    /// The chime and the notice of a period's end, as far as the user wants them.
    fn say_period_ended(&self, stage: Stage, window: &mut Window, cx: &mut Context<Self>) {
        let prefs = &self.state.preferences().journey;
        let audible = prefs.sound && !LaunchMode::current().is_background(); // an automation run stays silent
        if audible && !crate::media::audio::chime::ring(&self.state.media_dir()) {
            window.play_system_bell();
        }
        if prefs.period_notices {
            let key = if stage.is_break() { "journey.pomodoro.break_over" } else { "journey.pomodoro.work_over" };
            crate::ui::feedback::show(crate::domain::preferences::ToastKind::Notice, Notification::info(t!(key).to_string()).id::<PeriodNotice>(), window, cx);
        }
    }

    /// What a Pomodoro can work on now.
    pub(in crate::ui::features::shell) fn pomodoro_links(&self) -> Vec<LinkChoice> {
        let thought = self.feed.selected_thread_post_id.as_ref().map(|id| LinkChoice {
            link: PomodoroLink::Post { id: id.as_str().to_string() },
            label: t!("journey.pomodoro.link_thought", excerpt = excerpt(&self.state.resolve_wikilink_fast(id.as_str()), LABEL_CHARS)).to_string(),
        });
        let tasks = self.state.task_rows(&TaskFilter::default(), crate::time::local_now().date()).into_iter().take(LINKED_TASKS).map(|row| LinkChoice {
            label: t!("journey.pomodoro.link_task", task = excerpt(&row.entry.item.text, LABEL_CHARS)).to_string(),
            link: PomodoroLink::Task { post: row.post_id.as_str().to_string(), index: row.entry.index, text: row.entry.item.text },
        });
        let network = &self.state.active_network_id;
        let goals = self.review.learning.records.goals.iter().filter(|goal| &goal.network_id == network && !goal.completed).take(LINKED_GOALS).map(|goal| LinkChoice {
            link: PomodoroLink::Goal { id: goal.id.0.clone(), title: goal.title.clone() },
            label: t!("journey.pomodoro.link_goal", goal = excerpt(&goal.title, LABEL_CHARS)).to_string(),
        });
        thought.into_iter().chain(tasks).chain(goals).collect()
    }

    /// Opens what a Pomodoro worked on.
    pub(in crate::ui::features::shell) fn open_pomodoro_link(&mut self, link: PomodoroLink, window: &mut Window, cx: &mut Context<Self>) {
        match link {
            PomodoroLink::Post { id } | PomodoroLink::Task { post: id, .. } => self.reveal_post(PostId::from(id), window, cx),
            PomodoroLink::Goal { .. } => self.select_nav(NavigationTab::Review, window, cx),
        }
    }
}
