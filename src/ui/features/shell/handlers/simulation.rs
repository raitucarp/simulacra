//! Autonomous agent simulation: background LLM synthesis and post insertion.
//!
//! Every generation, whoever started it, goes through [`AppView::spawn_generation_as`]: it is
//! charged first (P12: today's budget, "Ask before spending" for what the user asked for, the
//! rate and depth limits for what agents write on their own), then reports LLM failures and
//! frees its slot in the scheduler's generation queue when it finishes. A failed call posts
//! nothing (U-13): the run is kept as failed, with Retry (see `failed_runs`).

use super::super::view::AppView;
use super::failed_runs::Asked;
use super::spend_agents::SpendOrigin;
use crate::agent::{DialecticEngine, JobKind, SimulationOutcome};
use crate::domain::post::TriggerMode;
use crate::domain::{NetworkId, Post, Profile, ProfileId};
use crate::ui::feedback::reason_text;
use gpui_kit::*;
use tokio::sync::oneshot::error::RecvError;

impl AppView {
    /// Triggers a synthesis for a specific network member agent (or the first active agent in
    /// the current network): by default a reply to the network's top post, or with
    /// [`TriggerMode::NewPost`] a new top-level post from its seed, started by `origin`.
    /// Returns whether a generation started.
    pub(super) fn trigger_simulation_for_agent(&mut self, agent_id: Option<ProfileId>, mode: TriggerMode, origin: SpendOrigin, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let kind = self.trigger_job_kind(mode);
        let (Some(agent), Some(kind)) = (self.simulation_agent(agent_id.as_ref()), kind) else {
            return false;
        };
        if !self.scheduler.queue.start_now(&agent.id) {
            return false;
        }
        let network = self.state.active_network_id.clone();
        self.spawn_generation_as(agent, Asked { kind, network, retry: false, origin }, window, cx)
    }

    /// Generates `agent`'s post of `kind` (a reply or a new post) that the user asked for, off
    /// the UI thread, then inserts it (or, when the model failed, keeps the run as failed and
    /// posts nothing) and releases the agent's queue slot. The caller must already have marked
    /// the agent in flight. Whether it started (it may be refused: see `charge_generation`).
    pub(super) fn spawn_generation(&mut self, agent: Profile, kind: JobKind, network: NetworkId, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.spawn_generation_as(agent, Asked { kind, network, retry: false, origin: SpendOrigin::Asked }, window, cx)
    }

    /// [`Self::spawn_generation`] of something the agent writes on its own.
    pub(super) fn spawn_standing(&mut self, agent: Profile, kind: JobKind, network: NetworkId, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.spawn_generation_as(agent, Asked { kind, network, retry: false, origin: SpendOrigin::Standing }, window, cx)
    }

    /// [`Self::spawn_generation`] of what was `asked`.
    pub(super) fn spawn_generation_as(&mut self, agent: Profile, asked: Asked, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let agent_id = agent.id.clone();
        if asked.kind.parent().is_some_and(|parent| self.state.get_post(&parent.post.id).is_none_or(|post| !self.state.may_read(&agent_id, post))) {
            self.scheduler.queue.complete(&agent_id); // N8: never answer a post outside the agent's scope
            return false;
        }
        let job = self.engine_job(agent, asked.kind.clone(), asked.network.clone());
        if let Err(refused) = self.charge_generation(&job, asked.origin) {
            self.generation_refused(&agent_id, asked, refused, window, cx);
            return false;
        }
        let rx = DialecticEngine::spawn_engine_simulation(job);
        cx.spawn_in(window, async move |entity, cx| {
            let outcome = rx.await;
            let _ = entity.update_in(cx, |this, window, cx| {
                this.finish_generation(&agent_id, asked, outcome, window, cx);
            });
        })
        .detach();
        true
    }

    /// Applies a finished generation (or its failure) and starts the next queued one.
    fn finish_generation(&mut self, agent_id: &ProfileId, asked: Asked, outcome: Result<SimulationOutcome, RecvError>, window: &mut Window, cx: &mut Context<Self>) {
        self.scheduler.queue.complete(agent_id);
        let result = match &outcome {
            Ok(SimulationOutcome { llm_error: None, reply, .. }) => Ok(Some(reply.id.clone())),
            Ok(SimulationOutcome { llm_error: Some(failure), .. }) => Err(reason_text(Some(failure.kind))),
            Err(_) => Err(reason_text(None)),
        };
        // A5: a run the user cancelled while it was writing is dropped here.
        if self.lab.runs.finished(agent_id, result) {
            match outcome {
                Ok(SimulationOutcome { llm_error: Some(failure), gate_key, .. }) => self.generation_failed(agent_id, asked, Some(failure), &gate_key, window, cx),
                Ok(outcome) => self.apply_generation(agent_id, outcome, window, cx),
                Err(_) => self.generation_failed(agent_id, asked, None, "", window, cx),
            }
        }
        self.pump_generation_queue(window, cx);
        self.pump_manual_run(agent_id, window, cx); // A5
        cx.notify();
    }

    /// Updates beliefs and inserts a written post, its thread and its reactions.
    fn apply_generation(&mut self, agent_id: &ProfileId, outcome: SimulationOutcome, window: &mut Window, cx: &mut Context<Self>) {
        let SimulationOutcome { reply, thread, gate_key, image_error, reactions, .. } = outcome;
        let answered = reply.reply_to_id.clone(); // R8: the post its reactions go to
        self.scheduler.failures.reset(&gate_key);
        if self.lab.failed.clear_agent(agent_id) {
            self.feed.stream.remeasure(); // its earlier failed run is answered now
        }
        if let Some(err) = image_error {
            eprintln!("simulacra: image generation failed: {err}");
        }
        if self.finish_version_ask(agent_id, &reply, window, cx) {
            return; // immutable posts: a version the agent was asked for, not a reply
        }
        if let Some(mark) = reply.extras.alchemy.clone().filter(|mark| !mark.key.is_empty()) {
            let answer = std::iter::once(&reply).chain(&thread).map(|post| post.content.as_str()).collect::<Vec<_>>().join("\n");
            return self.answer_alchemy(&mark, answer, window, cx); // alchemy: an AI node's answer stays off the feed
        }
        self.update_beliefs_from_reply(&reply, cx); // sb F1: only a model's reply updates beliefs
        for post in std::iter::once(reply).chain(thread) {
            self.insert_simulated_reply(post, window, cx);
        }
        if answered.is_some_and(|post| self.state.react_as_agent(&post, agent_id, &reactions, jiff::Timestamp::now()) > 0) {
            self.feed.stream.remeasure();
        }
    }

    /// Persists `post` and inserts it after its parent (a new top-level post goes first),
    /// reporting a failed vault write.
    fn insert_simulated_reply(&mut self, post: Post, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(err) = self.state.insert_reply_after_parent(post) {
            self.report_storage_failure(&err, window, cx);
        }
    }
}
