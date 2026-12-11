//! Autonomous dialectic reasoning engine for human-like network agents.
//!
//! Generates context-aware philosophical, technical, and dialectic syntheses
//! responding to network thoughts and grounding documents while honoring each
//! agent's full psychological, linguistic, and behavioral configuration.
//!
//! - [`prompts`]: system/user prompt assembly.
//! - [`run`]: LLM-backed generation (async, blocking, background thread).
//! - [`job`]: per-agent engine jobs (tools, structured output, images) on a worker thread.
//! - [`kind`]: what a job generates, a reply or a new top-level post from a seed.
//! - [`reply`]: the reply, root-post and follow-up constructors shared by every path.
//! - [`outcome`]: the written post, or the LLM failure that left nothing to post.
//! - [`progress`]: progress replies on to-dos delegated to the agent (D12).

mod job;
mod kind;
mod outcome;
mod progress; // D12: progress replies on delegated to-dos
mod prompts;
mod reply;
mod run;
mod versions; // immutable posts: agents revise their own posts

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_root;
#[cfg(test)]
mod tests_progress;
#[cfg(test)]
mod tests_files; // L13
#[cfg(test)]
mod tests_frame; // frames
#[cfg(test)]
mod tests_alchemy; // alchemy

pub use job::EngineJob;
pub use kind::JobKind;
pub use outcome::SimulationOutcome;
pub use prompts::PromptContext;
pub use versions::VersionTask;

/// LLM-powered Dialectic Reasoner for human-like agent synthesis.
pub struct DialecticEngine;
