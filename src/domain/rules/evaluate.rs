//! Whether a rule runs for an event: it is on, the event may set it off (not its own change,
//! not past the chain limit), it covers the post, its trigger is what happened, every
//! condition holds and it has not used up its runs for the hour.

use super::event::{Happening, PostEvent};
use super::facts::{actor_is, plain_tag, PostFacts};
use super::run::RunLog;
use super::spec::{RuleScope, RuleSpec, Trigger};
use crate::domain::{NetworkId, PostId};
use jiff::Timestamp;

/// A rule as the engine reads it: its post's id, network and writing time, and what it says.
#[derive(Debug, Clone, Copy)]
pub struct Rule<'a> {
    pub id: &'a PostId,
    pub network: &'a NetworkId,
    pub written: Timestamp,
    pub spec: &'a RuleSpec,
}

/// Whether `when` is about `happening` (and the event's actor, for replies).
pub fn trigger_matches(when: &Trigger, event: &PostEvent) -> bool {
    let same = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
    match (when, &event.happening) {
        (Trigger::Written, Happening::Written)
        | (Trigger::Quoted, Happening::Quoted)
        | (Trigger::Linked, Happening::Linked)
        | (Trigger::Answered, Happening::Answered)
        | (Trigger::Liked, Happening::Liked)
        | (Trigger::Edited, Happening::Edited) => true,
        (Trigger::Replied { by }, Happening::Replied) => actor_is(by, &event.actor),
        (Trigger::Tagged { tag }, Happening::Tagged(added)) => plain_tag(tag) == plain_tag(added),
        (Trigger::StateChanged { to }, Happening::StateChanged(state)) => to == state,
        (Trigger::GardenReached { stage }, Happening::GardenReached(reached)) => stage == reached,
        (Trigger::Filed { collection }, Happening::Filed(name)) => same(collection, name),
        _ => false,
    }
}

impl Rule<'_> {
    /// Whether the rule looks at `post` of `network` (a watched post never counts as written).
    pub fn covers(&self, post: &PostId, network: &NetworkId) -> bool {
        match &self.spec.scope {
            RuleScope::Watch(watched) => watched == post && self.spec.when != Trigger::Written,
            RuleScope::Matching => network == self.network,
        }
    }

    /// Whether the rule runs for `event` on a post with `facts`, given what it already did.
    pub fn fires(&self, event: &PostEvent, facts: &PostFacts, log: &RunLog) -> bool {
        self.spec.enabled
            && event.may_trigger(self.id)
            && self.covers(&event.post, &event.network)
            && trigger_matches(&self.spec.when, event)
            && facts.meets_all(&self.spec.conditions, event.at)
            && log.allows(self.id, self.spec.limits, event.at)
    }

    /// Whether the rule may run at `now` at all (on, and runs left this hour).
    pub fn may_run(&self, log: &RunLog, now: Timestamp) -> bool {
        self.spec.enabled && log.allows(self.id, self.spec.limits, now)
    }
}
