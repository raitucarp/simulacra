//! Generation entry points: LLM (async, blocking, background thread).
//!
//! No path makes up a reply when the model fails: the failure comes back in the
//! [`SimulationOutcome`] with an empty draft, and nothing is posted in the agent's name. The background
//! paths run through the per-agent engine runtime ([`super::job`]).

use super::job::EngineJob;
use super::kind::JobKind;
use super::outcome::SimulationOutcome;
use super::prompts::PromptContext;
use super::reply::build_reply;
use super::DialecticEngine;
use crate::agent::llm::LlmClient;
use crate::agent::runtime::{EnginePlan, GLOBAL_GATE_KEY};
use crate::domain::{AuthoredPost, NetworkId, Profile};
use tokio::sync::oneshot;

impl DialecticEngine {
    /// Asynchronously generates a persona reply using the configured LLM provider; when the
    /// request fails, the outcome carries the failure and an empty draft.
    pub async fn generate_llm_response(
        parent_post: &AuthoredPost,
        agent_profile: &Profile,
        network_id: &NetworkId,
        client: &LlmClient,
    ) -> SimulationOutcome {
        let system_prompt = Self::persona_system_prompt(agent_profile);
        let user_prompt = Self::persona_user_prompt(parent_post, agent_profile);
        let (content, llm_error) = match client.generate(&system_prompt, &user_prompt).await {
            Ok(text) => (text, None),
            Err(raw) => (String::new(), Some(client.describe_failure(&raw))),
        };
        let reply = build_reply(parent_post, agent_profile.clone(), network_id.clone(), content);
        SimulationOutcome { reply, thread: Vec::new(), llm_error, gate_key: GLOBAL_GATE_KEY.to_string(), image_error: None, reactions: Vec::new() }
    }

    /// Spawns a classic (global model, free text) simulation on a worker thread.
    pub fn spawn_background_simulation(
        parent_post: AuthoredPost,
        agent_profile: Profile,
        network_id: NetworkId,
        client: LlmClient,
    ) -> oneshot::Receiver<SimulationOutcome> {
        Self::spawn_grounded_simulation(parent_post, agent_profile, network_id, client, PromptContext::default())
    }

    /// [`Self::spawn_background_simulation`] with the network name and grounding sources
    /// passed to the agent's system prompt.
    pub fn spawn_grounded_simulation(
        parent_post: AuthoredPost,
        agent_profile: Profile,
        network_id: NetworkId,
        client: LlmClient,
        context: PromptContext,
    ) -> oneshot::Receiver<SimulationOutcome> {
        Self::spawn_engine_simulation(Self::classic_job(parent_post, agent_profile, network_id, client, context))
    }

    /// Synchronously generates a classic persona reply (an empty draft and the failure when
    /// the request fails).
    pub fn generate_llm_response_sync(
        parent_post: &AuthoredPost,
        agent_profile: &Profile,
        network_id: &NetworkId,
        client: LlmClient,
    ) -> SimulationOutcome {
        let job = Self::classic_job(parent_post.clone(), agent_profile.clone(), network_id.clone(), client, PromptContext::default());
        Self::run_engine_job(job)
    }

    /// A job for the classic engine: `client`, free text, no tools, no image.
    fn classic_job(parent: AuthoredPost, agent: Profile, network: NetworkId, client: LlmClient, context: PromptContext) -> EngineJob {
        EngineJob { kind: JobKind::Reply(parent), agent, network, context, plan: EnginePlan::from_client(client), tools: None, roll: 0 }
    }
}
