//! Running what the noted changes set off, and the timed rules that are due. Both stop after
//! [`MAX_RUNS_PER_SETTLE`] runs, so even a mistake in a chain cannot keep the app busy; the
//! changes left are looked at on the next settle.

use super::super::AppState;
use super::RuleOutcome;
use crate::domain::rules::{Happening, RuleCause};
use crate::domain::PostId;
use jiff::tz::TimeZone;
use jiff::Timestamp;

/// How many runs one settle carries out at most.
pub const MAX_RUNS_PER_SETTLE: usize = 32;

impl AppState {
    /// Runs the rules the noted changes set off, oldest change first; `collections` names the
    /// collections a post is filed in.
    pub fn settle_rules(&mut self, now: Timestamp, collections: &dyn Fn(&PostId) -> Vec<String>) -> Vec<RuleOutcome> {
        let mut outcomes = Vec::new();
        while outcomes.len() < MAX_RUNS_PER_SETTLE {
            let Some(event) = self.rules.next_event() else { break };
            for rule in self.rules_for(&event, collections(&event.post)) {
                let cause = event.next_cause(&rule);
                outcomes.extend(self.run_rule(&rule, Some(&event.post), event.happening.clone(), cause, now));
            }
        }
        outcomes
    }

    /// Runs the timed rules due at `now`.
    pub fn tick_rules(&mut self, now: Timestamp, tz: &TimeZone, collections: &dyn Fn(&PostId) -> Vec<String>) -> Vec<RuleOutcome> {
        let due = self.due_rules(now, tz, collections);
        due.into_iter()
            .take(MAX_RUNS_PER_SETTLE)
            .filter_map(|(rule, post)| {
                let cause = RuleCause { rule: rule.clone(), depth: 1 };
                self.run_rule(&rule, post.as_ref(), Happening::Timed, cause, now)
            })
            .collect()
    }
}
