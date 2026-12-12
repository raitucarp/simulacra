//! A generation that was not charged (P12): its queue slot is freed. A run the user asked for
//! is kept as failed with the reason (today's budget, an unapproved request) and Retry, like a
//! failed model call; agents writing on their own are told once a day that the budget is used
//! up, and simply wait for a later turn when the rate or depth limit holds them back.

use super::super::view::AppView;
use super::failed_runs::{alchemy_mark, Asked};
use super::failure_toast::ToastAction;
use super::spend::budget_day;
use super::spend_agents::{Refused, SpendOrigin};
use crate::agent::runtime::GLOBAL_GATE_KEY;
use crate::domain::post_actions::ActionFailureKind;
use crate::domain::ProfileId;
use crate::ui::feedback::reason_text;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;

impl AppView {
    /// `agent`'s generation of what was `asked` was `refused` before it started.
    pub(super) fn generation_refused(&mut self, agent: &ProfileId, asked: Asked, refused: Refused, window: &mut Window, cx: &mut Context<Self>) {
        self.scheduler.queue.complete(agent);
        let Refused::Told(kind) = refused else { return };
        if asked.origin == SpendOrigin::Standing {
            return self.tell_agents_wait(kind, window, cx);
        }
        let reason = reason_text(Some(kind));
        if let Some(mark) = alchemy_mark(&asked.kind) {
            return self.alchemy_failed(&mark, reason, cx);
        }
        self.versions.asks.remove(agent);
        self.lab.runs.finished(agent, Err(reason.clone()));
        self.lab.failed.record(agent, asked.kind, asked.network, Some(kind), Timestamp::now());
        self.feed.stream.remeasure();
        crate::ui::feedback::failure(reason, window, cx);
        cx.notify();
    }

    /// Tells the user, once a day, that agents wait for tomorrow's budget.
    fn tell_agents_wait(&mut self, kind: ActionFailureKind, window: &mut Window, cx: &mut Context<Self>) {
        let today = budget_day();
        if kind != ActionFailureKind::Budget || self.scheduler.budget_told.as_ref() == Some(&today) {
            return;
        }
        self.scheduler.budget_told = Some(today);
        let note = Notification::warning(t!("spend.agents_wait.body").to_string()).title(t!("spend.agents_wait.title").to_string());
        let note = self.with_toast_action(note, GLOBAL_GATE_KEY, ToastAction::Settings, cx);
        crate::ui::feedback::alert(note, window, cx);
    }
}
