//! Whether a request may go to the model now. The shared daily budget and "Ask before
//! spending" are checked by the shell's one spending path; this is what comes first.

use crate::domain::preferences::AgentPrefs;

/// What stands between the user and a generated agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    /// The request may go out.
    Ready,
    /// No language-model key is set: the sheet explains and offers the offline roll.
    NoKey,
    /// Inside the user's quiet hours: the sheet asks before spending (or rolls offline).
    Quiet,
}

impl Gate {
    /// Stable key (locale keys `conjure.gate.<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::NoKey => "no_key",
            Self::Quiet => "quiet",
        }
    }
}

/// The gate for a request at local `hour`; `confirmed` once the user chose "Generate anyway".
pub fn gate(has_key: bool, agents: &AgentPrefs, hour: u32, confirmed: bool) -> Gate {
    if !has_key {
        Gate::NoKey
    } else if agents.is_quiet_at(hour) && !confirmed {
        Gate::Quiet
    } else {
        Gate::Ready
    }
}
