//! A5: the run the user started from an agent's profile: starting it (at once, or queued
//! behind the agent's current generation), following it to its post, and cancelling it.

use super::super::view::AppView;
use super::spend_agents::SpendOrigin;
use crate::agent::schedule::RunStatus;
use crate::domain::post::TriggerMode;
use crate::domain::ProfileId;
use crate::ui::features::roster::RunEvent;
use gpui_kit::*;

/// Why a run did not start (no post to answer, or the agent may not read it).
fn not_started() -> String {
    rust_i18n::t!("ai_failure.reason.not_started").to_string()
}

impl AppView {
    /// A4: the dialog's "Write": runs `mode` for `agent` now, or queues it while the agent
    /// is already writing.
    pub(crate) fn start_manual_trigger(&mut self, agent: ProfileId, mode: TriggerMode, window: &mut Window, cx: &mut Context<Self>) {
        self.start_run_as(agent, mode, SpendOrigin::Approved, window, cx);
    }

    /// [`Self::start_manual_trigger`] started by `origin` (P13: a new agent's introduction is
    /// asked through the spend confirm, and followed like any run the user started).
    pub(super) fn start_run_as(&mut self, agent: ProfileId, mode: TriggerMode, origin: SpendOrigin, window: &mut Window, cx: &mut Context<Self>) {
        let busy = self.scheduler.queue.is_in_flight(&agent);
        if self.lab.runs.request(&agent, mode.clone(), busy) == Some(RunStatus::Writing) && !self.trigger_simulation_for_agent(Some(agent.clone()), mode, origin, window, cx) {
            self.lab.runs.finished(&agent, Err(not_started()));
        }
        cx.notify();
    }

    /// The run status's Retry of a run that left no failed run: the same request anew, asked
    /// like any other (P12), then started as the dialog would.
    pub(super) fn retry_manual_trigger(&mut self, agent: ProfileId, mode: TriggerMode, window: &mut Window, cx: &mut Context<Self>) {
        let estimate = self.trigger_estimate(&agent, &mode).filter(|run| run.uses_model());
        let model = self.simulation_agent(Some(&agent)).map(|profile| crate::agent::runtime::EnginePlan::model_of(&profile.config.engine, &self.state.llm_settings, &self.state.credentials).0);
        if let (Some(run), Some(model)) = (estimate, model) {
            let ask = crate::domain::spend::SpendEstimate::from(run).with_model(model);
            let (again, retry) = (agent.clone(), mode.clone());
            if self.confirm_spend(ask, Box::new(move |this, window, cx| this.start_manual_trigger(again, retry, window, cx)), cx) {
                return;
            }
        }
        self.start_manual_trigger(agent, mode, window, cx);
    }

    /// Starts `agent`'s queued run once its generation has ended.
    pub(super) fn pump_manual_run(&mut self, agent: &ProfileId, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(mode) = self.lab.runs.take_queued(agent) {
            if !self.trigger_simulation_for_agent(Some(agent.clone()), mode, SpendOrigin::Approved, window, cx) {
                self.lab.runs.finished(agent, Err(not_started()));
            }
        }
    }

    /// The status line's Cancel, Retry and Dismiss.
    pub(crate) fn run_status_event(&mut self, event: RunEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            RunEvent::Cancel(agent) => {
                self.lab.runs.cancel(&agent);
            }
            RunEvent::Retry(agent) => self.retry_agent_run(agent, window, cx),
            RunEvent::Dismiss(agent) => {
                self.lab.runs.dismiss(&agent);
                if self.lab.failed.clear_agent(&agent) {
                    self.feed.stream.remeasure(); // the same run, in the stream
                }
            }
        }
        cx.notify();
    }
}
