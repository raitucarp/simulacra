//! A5: the run the user started from an agent's profile: starting it (at once, or queued
//! behind the agent's current generation), following it to its post, and cancelling it.

use super::super::view::AppView;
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
        let busy = self.scheduler.queue.is_in_flight(&agent);
        if self.lab.runs.request(&agent, mode.clone(), busy) == Some(RunStatus::Writing) && !self.trigger_simulation_for_agent(Some(agent.clone()), mode, window, cx) {
            self.lab.runs.finished(&agent, Err(not_started()));
        }
        cx.notify();
    }

    /// Starts `agent`'s queued run once its generation has ended.
    pub(super) fn pump_manual_run(&mut self, agent: &ProfileId, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(mode) = self.lab.runs.take_queued(agent) {
            if !self.trigger_simulation_for_agent(Some(agent.clone()), mode, window, cx) {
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
