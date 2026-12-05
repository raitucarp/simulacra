//! The values a choice can take from a list: who, which state, which stage, how often, which
//! agent. Each alternative keeps the rest of the choice (a timed rule keeps its moment).

use crate::domain::post::garden::Maturity;
use crate::domain::rules::{Actor, Condition, KindIs, Repeat, RuleAction, Trigger};
use crate::domain::symbols::EntryState;
use crate::domain::ProfileId;

const REPEATS: [Option<Repeat>; 4] = [None, Some(Repeat::Daily), Some(Repeat::Weekly), Some(Repeat::Monthly)];
const KINDS: [KindIs; 3] = [KindIs::Question, KindIs::Todo, KindIs::Feeling];

/// Me, any agent, anyone, then each agent by name.
pub fn actors(agents: &[ProfileId]) -> Vec<Actor> {
    let mut all = vec![Actor::Me, Actor::AnyAgent, Actor::Anyone];
    all.extend(agents.iter().cloned().map(Actor::Agent));
    all
}

/// The alternatives of `when`'s listed value (none when it has no such value).
pub fn trigger_values(when: &Trigger, agents: &[ProfileId]) -> Vec<Trigger> {
    match when {
        Trigger::Replied { .. } => actors(agents).into_iter().map(|by| Trigger::Replied { by }).collect(),
        Trigger::StateChanged { .. } => EntryState::ALL.map(|to| Trigger::StateChanged { to }).to_vec(),
        Trigger::GardenReached { .. } => Maturity::ALL.iter().map(|&stage| Trigger::GardenReached { stage }).collect(),
        Trigger::At { moment, .. } => REPEATS.map(|repeat| Trigger::At { moment: *moment, repeat }).to_vec(),
        _ => Vec::new(),
    }
}

/// The alternatives of `condition`'s listed value.
pub fn condition_values(condition: &Condition, agents: &[ProfileId]) -> Vec<Condition> {
    match condition {
        Condition::Author(_) => actors(agents).into_iter().map(Condition::Author).collect(),
        Condition::Kind(_) => KINDS.map(Condition::Kind).to_vec(),
        Condition::State(_) => EntryState::ALL.map(Condition::State).to_vec(),
        Condition::Garden(_) => Maturity::ALL.iter().copied().map(Condition::Garden).collect(),
        _ => Vec::new(),
    }
}

/// The alternatives of `action`'s listed value.
pub fn action_values(action: &RuleAction, agents: &[ProfileId]) -> Vec<RuleAction> {
    match action {
        RuleAction::AskAgent { .. } => std::iter::once(None).chain(agents.iter().cloned().map(Some)).map(|agent| RuleAction::AskAgent { agent }).collect(),
        RuleAction::SetState { .. } => EntryState::ALL.map(|state| RuleAction::SetState { state }).to_vec(),
        RuleAction::SetGarden { .. } => Maturity::ALL.iter().map(|&stage| RuleAction::SetGarden { stage }).collect(),
        _ => Vec::new(),
    }
}
