//! "Ask before spending" (Settings › AI & Models): what an AI action the user starts is about
//! to send, and what this session has allowed so far. The shell asks through a confirm before
//! an action runs; the budget path charges a request only while [`SpendConsent::allows`] it.
//!
//! An action asks unless it is small: no more requests than "Don't ask for up to" (or than a
//! confirm whose "Don't ask again" was ticked), and no more than a quarter of what today's
//! budget has left. One tick on a one-request confirm never silences a ten-request debate.

mod estimate;
mod pace;
mod trigger; // A4: a manual agent run
mod usage;
#[cfg(test)]
mod trigger_tests;
#[cfg(test)]
mod usage_tests;

pub use estimate::{debate_estimate, debate_requests, experiment_requests, SpendEstimate};
pub use pace::PostPace;
pub use trigger::{trigger_estimate, TriggerEstimate};
pub use usage::{month_of, SourceUsage, UsageLedger, UsageRow, UsageSource, UsageTotal};

/// An action asks when it needs more than this share (1 in 4) of what today's budget has left.
const BIG_SHARE: u32 = 4;

/// When to ask: the preference, its "Don't ask for up to" size, and what today has left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AskRule {
    pub ask: bool,
    /// Actions of up to this many requests run without a confirm (0: every action asks).
    pub quiet_up_to: u32,
    /// Requests today's budget still allows (`None` without a daily limit).
    pub left: Option<u32>,
}

/// What this session allowed (kept by the shell for as long as the window lives).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SpendConsent {
    /// The largest action a ticked "Don't ask again this session" covers (0: none).
    remembered: u32,
    /// Requests the last confirm (or quiet start) allowed that are not sent yet.
    granted: u32,
    /// A confirm was just accepted; the action it was asked for has not started yet.
    approved: bool,
}

impl SpendConsent {
    /// Whether starting an action of `estimate` must ask first.
    pub fn must_ask(self, rule: AskRule, estimate: &SpendEstimate) -> bool {
        if !rule.ask || self.approved {
            return false;
        }
        let small = estimate.requests <= rule.quiet_up_to.max(self.remembered);
        let big_share = rule.left.is_some_and(|left| estimate.requests.saturating_mul(BIG_SHARE) > left);
        !small || big_share
    }

    /// The action starts without a confirm now: one just accepted uses up its approval, a
    /// small one is allowed what it states.
    pub fn proceeding(self, estimate: &SpendEstimate) -> Self {
        match self.approved {
            true => Self { approved: false, ..self },
            false => Self { granted: estimate.requests, ..self },
        }
    }

    /// The user accepted a confirm for `estimate`; `remember` stops asking this session for
    /// actions of up to its size.
    pub fn granted(self, estimate: &SpendEstimate, remember: bool) -> Self {
        let remembered = if remember { self.remembered.max(estimate.requests) } else { self.remembered };
        Self { remembered, granted: estimate.requests, approved: true }
    }

    /// Whether one request may be charged now without asking.
    pub const fn allows(self, ask: bool) -> bool {
        !ask || self.granted > 0
    }

    /// After one request was charged.
    pub const fn spent(self) -> Self {
        Self { granted: self.granted.saturating_sub(1), ..self }
    }

    /// The largest action "Don't ask again this session" covers (0: none).
    pub const fn remembered(self) -> u32 {
        self.remembered
    }
}

#[cfg(test)]
mod tests;
