//! How many AI requests an action will send, as the confirm states it before anything runs,
//! with the tokens it sends and may get back (about) and the model it goes to when known.

use crate::domain::arena::debate::{Debate, DebateSetup, Phase, JUDGE_ANSWER_TOKENS, TURN_ANSWER_TOKENS};
use crate::domain::arena::lab::{Experiment, DOSSIER_TOKEN_ESTIMATE};
use crate::domain::arena::ArenaId;
use crate::domain::embedding::estimate_tokens;

/// A judged debate asks the judge, then maps the transcript's arguments.
const JUDGING_REQUESTS: u32 = 2;
/// A belief update's prompt and answer, about.
const UPDATE_TOKENS: u32 = 900;

/// What one action is about to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpendEstimate {
    pub requests: u32,
    /// Tokens sent and the most that may come back, about (0 when not known before it runs).
    pub tokens: u32,
    /// Where it goes ("OpenAI · gpt-4o"); empty for the default model.
    pub model: String,
}

impl SpendEstimate {
    /// An action of `requests` requests (at least one: asking is for something that sends).
    pub const fn requests(requests: u32) -> Self {
        Self { requests: if requests == 0 { 1 } else { requests }, tokens: 0, model: String::new() }
    }

    /// A single request.
    pub const fn one() -> Self {
        Self::requests(1)
    }

    /// The same, with about `tokens` tokens.
    pub fn with_tokens(self, tokens: u32) -> Self {
        Self { tokens, ..self }
    }

    /// The same, sent to `model`.
    pub fn with_model(self, model: impl Into<String>) -> Self {
        Self { model: model.into(), ..self }
    }

    /// Both estimates as one action (the first model named wins).
    pub fn and(self, other: Self) -> Self {
        let model = if self.model.is_empty() { other.model } else { self.model };
        Self { requests: self.requests.saturating_add(other.requests), tokens: self.tokens.saturating_add(other.tokens), model }
    }
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// The requests a debate still needs: its unspoken slots, the judge and the argument map, and
/// one belief update per debater once it is judged (zero once it is done).
pub fn debate_requests(debate: &Debate) -> u32 {
    let updates = count(debate.setup.debaters.len());
    match debate.phase() {
        Phase::Done => 0,
        Phase::Judging => JUDGING_REQUESTS + updates,
        Phase::Speaking(_) => count(debate.total_turns().saturating_sub(debate.turns.len())) + JUDGING_REQUESTS + updates,
    }
}

/// What starting a debate of `setup` would send: every request, and about how many tokens
/// (each turn carries the debater's dossier and the motion; the judge reads every turn).
pub fn debate_estimate(setup: &DebateSetup) -> SpendEstimate {
    let fresh = Debate::new(ArenaId::new(String::new()), setup.clone(), jiff::Timestamp::UNIX_EPOCH);
    let turns = count(fresh.total_turns());
    let per_turn = estimate_tokens([setup.motion.as_str()]).saturating_add(DOSSIER_TOKEN_ESTIMATE).saturating_add(TURN_ANSWER_TOKENS);
    let judging = TURN_ANSWER_TOKENS.saturating_mul(turns).saturating_add(JUDGE_ANSWER_TOKENS).saturating_mul(JUDGING_REQUESTS);
    let updates = UPDATE_TOKENS.saturating_mul(count(setup.debaters.len()));
    SpendEstimate::requests(debate_requests(&fresh)).with_tokens(per_turn.saturating_mul(turns).saturating_add(judging).saturating_add(updates))
}

/// The requests an experiment still needs: one per unanswered cell and agent, then one belief
/// update per agent.
pub fn experiment_requests(experiment: &Experiment) -> u32 {
    let pending = count(experiment.pending().len());
    if pending == 0 {
        return 0;
    }
    pending + count(experiment.agents.len())
}
