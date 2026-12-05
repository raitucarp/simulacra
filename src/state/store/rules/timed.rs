//! Timed rules on the heartbeat: which rules are due, and for which posts.

use super::super::AppState;
use crate::domain::rules::{Rule, RuleScope, Trigger};
use crate::domain::PostId;
use jiff::tz::TimeZone;
use jiff::Timestamp;

/// A timed rule that is due, and the post it is due for (none for a moment without one).
pub type DueRule = (PostId, Option<PostId>);

impl AppState {
    /// The timed rules due at `now`, oldest rule first; `collections` names the collections a
    /// post is filed in. A rule is listed for at most as many posts as it may still run for.
    pub fn due_rules(&self, now: Timestamp, tz: &TimeZone, collections: &dyn Fn(&PostId) -> Vec<String>) -> Vec<DueRule> {
        if self.rules.paused {
            return Vec::new();
        }
        let mut due = Vec::new();
        for (rule, spec) in self.rules.rules() {
            let reading = Rule { id: &rule.id, network: &rule.network_id, written: rule.created_at, spec };
            let watched = match &spec.scope {
                RuleScope::Watch(post) => Some(post.clone()),
                RuleScope::Matching => None,
            };
            if matches!(spec.when, Trigger::At { .. }) {
                if reading.moment_due(&self.rules.log, now, tz) {
                    due.push((rule.id.clone(), watched));
                }
                continue;
            }
            let candidates = self.posts.iter().filter(|post| watched.as_ref().map_or(post.network_id == rule.network_id, |id| &post.id == id));
            let waiting = candidates.filter(|post| reading.waits_out(&post.id, &self.rule_facts(post, collections(&post.id)), &self.rules.log, now));
            due.extend(waiting.take(usize::from(spec.limits.per_hour)).map(|post| (rule.id.clone(), Some(post.id.clone()))));
        }
        due
    }
}
