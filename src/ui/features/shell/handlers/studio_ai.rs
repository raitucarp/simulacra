//! The Text studio's AI modifiers: one "Run" asks an agent for one stage's answer, through the
//! generation queue and its gates (quiet hours, a key, the failure backoff, the spend check,
//! who may read the post). The answer is kept with the post under the stage's input hash, so
//! the stack shows it until the text before it changes. Never posted, never illustrated.

use super::super::studio_host::StudioRun;
use super::super::view::AppView;
use crate::agent::{DialecticEngine, JobKind, SimulationOutcome};
use crate::domain::text_ops::{clean_answer, StageStatus};
use crate::domain::{Post, PostId, Profile};
use crate::ui::features::data::tr;
use gpui_kit::*;
use tokio::sync::oneshot::error::RecvError;

/// The parameter naming the agent of the persona voice.
const AGENT_PARAM: &str = "agent";

/// `agent` as the studio runs it: plain text, no tools.
fn text_only(agent: &Profile) -> Profile {
    let mut agent = agent.clone();
    agent.config.engine.tools.clear();
    agent
}

impl AppView {
    /// The agent to run a stage: the one the modifier names, else the first of the post's
    /// network with a key and not backing off.
    fn studio_agent(&self, post: &Post, wanted: &str) -> Option<Profile> {
        let able = |agent: &&Profile| agent.is_agent() && agent.network_id.as_ref().is_none_or(|n| *n == post.network_id) && self.engine_allowed(agent) && self.state.may_read(&agent.id, post);
        let named = |agent: &&Profile| wanted.is_empty() || agent.id.as_str() == wanted;
        self.state.user_profiles.iter().filter(named).find(able).cloned()
    }

    /// The prompt and input hash of `modifier`'s stage, when it waits for an answer.
    fn waiting_stage(&self, modifier: u32, cx: &App) -> Option<(String, String)> {
        let session = self.studio.open.as_ref()?;
        let run = session.studio.run(&self.studio_source(cx)?);
        run.stages.into_iter().find(|stage| stage.id == modifier).and_then(|stage| match stage.status {
            StageStatus::Waiting { hash, prompt } => Some((hash, prompt)),
            _ => None,
        })
    }

    fn studio_problem(&mut self, key: &str) {
        if let Some(session) = self.studio.open.as_mut() {
            session.problem = Some(tr(key));
        }
    }

    /// Asks an agent for `modifier`'s answer.
    pub(in crate::ui::features::shell) fn run_studio_stage(&mut self, modifier: u32, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.studio.open.as_ref() else { return };
        let (post_id, busy) = (session.post.clone(), session.running.iter().any(|run| run.modifier == modifier));
        let wanted = session.studio.stack.modifiers.iter().find(|m| m.id == modifier).map(|m| m.params.text(AGENT_PARAM).to_string()).unwrap_or_default();
        let (Some(post), Some((hash, prompt))) = (self.state.get_post(&post_id).cloned(), self.waiting_stage(modifier, cx)) else { return };
        if busy || post.is_locked() {
            return;
        }
        if self.state.preferences().agents.is_quiet_at(crate::time::local_now().hour() as u32) {
            return self.studio_problem("studio.quiet");
        }
        let Some(agent) = self.studio_agent(&post, &wanted) else { return self.studio_problem("studio.no_agent") };
        let estimate = self.agent_estimate(&text_only(&agent), &JobKind::TextOp { source: self.state.authored(&post), prompt: prompt.clone() }, &post.network_id);
        if self.confirm_spend(estimate, Box::new(move |this, window, cx| this.run_studio_stage(modifier, window, cx)), cx) {
            return;
        }
        if !self.scheduler.queue.start_now(&agent.id) {
            return self.studio_problem("studio.busy");
        }
        self.spawn_studio_run(StudioRun { modifier, hash, agent: agent.id.clone() }, agent, &post, prompt, window, cx);
    }

    /// Runs the job off the UI thread: plain text, no tools, no picture.
    fn spawn_studio_run(&mut self, run: StudioRun, agent: Profile, post: &Post, prompt: String, window: &mut Window, cx: &mut Context<Self>) {
        let mut job = self.engine_job(text_only(&agent), JobKind::TextOp { source: self.state.authored(post), prompt }, post.network_id.clone());
        (job.tools, job.plan.image, job.plan.structured) = (None, None, None);
        if let Err(refused) = self.charge_generation(&job, super::spend_agents::SpendOrigin::Asked) {
            self.scheduler.queue.complete(&run.agent); // P12: charged like any agent's request
            let kind = match refused { super::spend_agents::Refused::Told(kind) => kind, super::spend_agents::Refused::Held => crate::domain::post_actions::ActionFailureKind::Budget };
            return self.studio_problem(&format!("ai_failure.reason.{}", kind.key()));
        }
        if let Some(session) = self.studio.open.as_mut() {
            session.problem = None;
            session.running.push(run.clone());
        }
        let post_id = post.id.clone();
        let rx = DialecticEngine::spawn_engine_simulation(job);
        cx.spawn_in(window, async move |entity, cx| {
            let outcome = rx.await;
            let _ = entity.update_in(cx, |this, window, cx| this.finish_studio_run(&post_id, &run, outcome, window, cx));
        })
        .detach();
        cx.notify();
    }

    /// Keeps a finished answer with its post, or reports why there is none.
    fn finish_studio_run(&mut self, post: &PostId, run: &StudioRun, outcome: Result<SimulationOutcome, RecvError>, window: &mut Window, cx: &mut Context<Self>) {
        self.scheduler.queue.complete(&run.agent);
        if let Some(session) = self.studio.on(post) {
            session.running.retain(|running| running != run);
        }
        let answer = match outcome {
            Ok(SimulationOutcome { llm_error: Some(failure), gate_key, .. }) => {
                self.report_llm_failure(&gate_key, failure, super::failure_toast::FailureToast { retry: None, forced: true }, window, cx);
                None
            }
            Ok(outcome) => {
                self.scheduler.failures.reset(&outcome.gate_key);
                clean_answer(&outcome.reply.content)
            }
            Err(_) => None,
        };
        match answer {
            Some(text) => self.keep_studio_answer(post, &run.hash, &text),
            None => self.studio_problem("studio.failed"),
        }
        self.pump_generation_queue(window, cx);
        cx.notify();
    }

    fn keep_studio_answer(&mut self, post: &PostId, hash: &str, text: &str) {
        match self.studio.on(post) {
            Some(session) => {
                session.studio.remember(hash, text);
                self.save_studio();
            }
            None => {
                let mut studio = self.state.text_studio(post);
                studio.remember(hash, text);
                let _ = self.state.save_text_studio(post, studio);
            }
        }
    }
}
