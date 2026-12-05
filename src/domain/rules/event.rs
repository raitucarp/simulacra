//! What happened to a post, as rules see it. The store notes one event per change; a change
//! a rule made carries that rule as its cause, so chains can be followed and stopped.

use crate::domain::post::garden::Maturity;
use crate::domain::symbols::EntryState;
use crate::domain::{NetworkId, PostId, ProfileId};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// How long a chain of rules may grow: a rule run caused by a third rule run in a row does
/// not cause another.
pub const MAX_CHAIN: u8 = 3;

/// Who caused a change.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActorKind {
    /// The user, under any of their identities.
    Me,
    Agent(ProfileId),
}

/// The rule run behind a change, and how deep in a chain it is (1 for a rule run that a
/// person's change set off).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleCause {
    pub rule: PostId,
    pub depth: u8,
}

impl RuleCause {
    /// Whether a change with this cause may still set off a rule.
    pub fn may_continue(&self) -> bool {
        self.depth < MAX_CHAIN
    }
}

/// What happened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Happening {
    Written,
    /// The post got a reply; the event's actor wrote it.
    Replied,
    Quoted,
    Linked,
    Answered,
    Tagged(String),
    StateChanged(EntryState),
    GardenReached(Maturity),
    Filed(String),
    Liked,
    Edited,
    /// A timed rule's moment or wait came (set by the heartbeat, never by the store).
    Timed,
}

/// One change of one post.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostEvent {
    pub happening: Happening,
    /// The post it happened to (the parent of a reply, the quoted post of a quote).
    pub post: PostId,
    pub network: NetworkId,
    pub actor: ActorKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<RuleCause>,
    pub at: Timestamp,
}

impl PostEvent {
    /// The cause a rule run set off by this event carries.
    pub fn next_cause(&self, rule: &PostId) -> RuleCause {
        RuleCause { rule: rule.clone(), depth: self.cause.as_ref().map_or(1, |cause| cause.depth + 1) }
    }

    /// Whether this event may set off `rule`: never its own change, never past the chain limit.
    pub fn may_trigger(&self, rule: &PostId) -> bool {
        self.cause.as_ref().is_none_or(|cause| &cause.rule != rule && cause.may_continue())
    }
}
