//! The result of one agent generation: the reply plus any LLM failure behind it.

use crate::agent::llm::LlmFailure;
use crate::domain::Post;

/// A generated reply, or (when the LLM could not be used) why there is none.
#[derive(Debug, Clone)]
pub struct SimulationOutcome {
    /// The generated post: a reply, or a new top-level post (`reply_to_id` is `None`). When
    /// `llm_error` is set it is only the empty draft naming what was asked: never posted.
    pub reply: Post,
    /// Follow-up posts chained under `reply` (structured thread parts), in order.
    pub thread: Vec<Post>,
    /// `Some` when the model failed: nothing was written.
    pub llm_error: Option<LlmFailure>,
    /// Failure-gate key of the engine that ran (credential, provider or custom URL).
    pub gate_key: String,
    /// Why a triggered image could not be generated (redacted); the post was kept.
    pub image_error: Option<String>,
    /// Emoji the agent gives the post it answered (R8: only replies, and only while it may
    /// react); the store applies them within the agent's hourly limit.
    pub reactions: Vec<String>,
}
