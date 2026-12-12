//! Agents spend too (P12, U-19). Every generation is charged before it runs, with the real
//! system prompt: its requests (one, or one per tool step) and about its tokens go against
//! today's budget and into the usage ledger under the agent. What the user asked for must
//! also have been allowed by "Ask before spending"; what agents write on their own must fit
//! the rate limit, the reply depth limit and the quiet hours (Settings › Agents): the one
//! place quiet hours are checked, so they hold only what agents write on their own (P13).

use super::super::view::AppView;
use crate::agent::runtime::EnginePlan;
use crate::agent::{DialecticEngine, EngineJob, JobKind, PromptContext};
use crate::domain::post_actions::ActionFailureKind;
use crate::domain::spend::{trigger_estimate, SpendEstimate, UsageSource};
use crate::domain::{NetworkId, Post, Profile};
use crate::domain::post::TriggerMode;
use crate::domain::ProfileId;
use gpui_kit::{Context, Window};
use jiff::Timestamp;

/// Replies walked up at most when measuring a thread's depth.
const MAX_DEPTH_WALK: u32 = 64;

/// Who started a generation, which decides what it is checked against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui::features::shell) enum SpendOrigin {
    /// The user asked, through the spend confirm (or as a small action that skips it).
    Asked,
    /// The user approved this run in its own dialog, which stated its cost ("Write a post…").
    Approved,
    /// The agent writes on its own: the scheduler, a rule, a handed-over to-do, a rethink.
    Standing,
}

/// Why a generation did not start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui::features::shell) enum Refused {
    /// A reason to tell the user (today's budget, an unapproved request).
    Told(ActionFailureKind),
    /// Held back by the rate limit or the reply depth limit: it waits for a later turn.
    Held,
}

impl AppView {
    /// What `agent` writing `kind` with `context` would send: its requests, the prompt per
    /// request plus the reply cap, and the model it goes to.
    pub(in crate::ui::features::shell) fn generation_estimate(&self, agent: &Profile, kind: &JobKind, context: &PromptContext) -> SpendEstimate {
        let (system, user) = (DialecticEngine::system_prompt_in(agent, context), kind.user_prompt(agent));
        let engine = &agent.config.engine;
        let (model, max_tokens) = EnginePlan::model_of(engine, &self.state.llm_settings, &self.state.credentials);
        let steps = if engine.tools.is_empty() { 0 } else { engine.max_tool_steps };
        let run = trigger_estimate(&[system.as_str(), user.as_str()], max_tokens, steps, true);
        SpendEstimate::from(run).with_model(model)
    }

    /// The estimate of asking `agent` for `kind` in `network`, before its job is built.
    pub(in crate::ui::features::shell) fn agent_estimate(&self, agent: &Profile, kind: &JobKind, network: &NetworkId) -> SpendEstimate {
        let context = PromptContext { beliefs: self.belief_dossier(&agent.id), ..self.prompt_context(network) };
        self.generation_estimate(agent, kind, &context)
    }

    /// What asking each agent of `asks` in `network` would send, as one action.
    pub(in crate::ui::features::shell) fn asks_estimate(&self, asks: &[(Profile, JobKind)], network: &NetworkId) -> SpendEstimate {
        let each = asks.iter().map(|(agent, kind)| self.agent_estimate(agent, kind, network));
        each.reduce(SpendEstimate::and).unwrap_or_else(SpendEstimate::one)
    }

    /// Replies above `post` (0 for a top-level post).
    pub(in crate::ui::features::shell) fn reply_depth(&self, post: &Post) -> u32 {
        let (mut depth, mut above) = (0, post.reply_to_id.clone());
        while let Some(id) = above.filter(|_| depth < MAX_DEPTH_WALK) {
            depth += 1;
            above = self.state.get_post(&id).and_then(|parent| parent.reply_to_id.clone());
        }
        depth
    }

    /// Whether an agent may answer `post` on its own: the answer stays within the depth limit.
    pub(in crate::ui::features::shell) fn within_reply_depth(&self, post: &Post) -> bool {
        self.reply_depth(post) < self.state.preferences().agents.reply_depth_limit
    }

    /// Whether agents may start writing on their own now (the rate limit has room).
    pub(in crate::ui::features::shell) fn pace_has_room(&self) -> bool {
        self.scheduler.pace.has_room(Timestamp::now(), self.state.preferences().agents.posts_per_hour)
    }

    /// Charges `job`, started by `origin`, before it runs.
    pub(super) fn charge_generation(&mut self, job: &EngineJob, origin: SpendOrigin) -> Result<(), Refused> {
        let ask = self.state.preferences().ai.ask_before_spending;
        if origin == SpendOrigin::Asked && !self.spend.consent.allows(ask) {
            return Err(Refused::Told(ActionFailureKind::Unapproved));
        }
        let replying = matches!(job.kind, JobKind::Reply(_) | JobKind::Lens { .. });
        let too_deep = replying && job.kind.parent().is_some_and(|parent| !self.within_reply_depth(&parent.post));
        if origin == SpendOrigin::Standing && (!self.pace_has_room() || too_deep || self.is_quiet_now()) {
            return Err(Refused::Held);
        }
        let estimate = self.generation_estimate(&job.agent, &job.kind, &job.context);
        if !self.budget_allows(estimate.requests, estimate.tokens) {
            return Err(Refused::Told(ActionFailureKind::Budget));
        }
        self.record_spend(UsageSource::Agent(job.agent.id.clone()), estimate.requests, estimate.tokens);
        match origin {
            SpendOrigin::Asked => self.spend.consent = self.spend.consent.spent(),
            SpendOrigin::Standing => self.scheduler.pace.started(Timestamp::now()),
            SpendOrigin::Approved => {}
        }
        Ok(())
    }

    /// Retry of failed run `id` asks first, like any request the user starts (true: it waits).
    pub(super) fn confirm_retry(&mut self, id: u64, cx: &mut Context<Self>) -> bool {
        let Some(run) = self.lab.failed.all().iter().find(|run| run.id == id).cloned() else { return false };
        let Some(agent) = self.profile_of(&run.agent).filter(|profile| profile.is_agent()).cloned() else { return false };
        let estimate = self.agent_estimate(&agent, &run.kind, &run.network);
        self.confirm_spend(estimate, Box::new(move |this, window, cx| this.retry_failed_run(id, window, cx)), cx)
    }

    /// The new agent's introduction post (the forge's "Introduce them"), asked like any request
    /// and followed on its profile like any run the user started (P13: a post of its own, so it
    /// works in an empty network too).
    pub(in crate::ui::features::shell) fn ask_for_intro(&mut self, id: ProfileId, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(agent), Some(kind)) = (self.simulation_agent(Some(&id)), self.trigger_job_kind(TriggerMode::Introduce)) else { return };
        let estimate = self.agent_estimate(&agent, &kind, &self.state.active_network_id.clone());
        let again = id.clone();
        if !self.confirm_spend(estimate, Box::new(move |this, window, cx| this.ask_for_intro(again, window, cx)), cx) {
            self.start_run_as(id, TriggerMode::Introduce, SpendOrigin::Asked, window, cx);
        }
    }
}
