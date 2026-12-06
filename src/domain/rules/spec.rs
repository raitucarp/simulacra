//! What a rule says: when something happens to which posts, if what holds, then what to do.
//! It is stored as the `kind_json` of a rule post, so field and variant names are persisted:
//! never rename one.

use crate::domain::post::garden::Maturity;
use crate::domain::symbols::EntryState;
use crate::domain::{PostId, ProfileId};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// How many times a rule may run in an hour unless it says otherwise.
pub const DEFAULT_RUNS_PER_HOUR: u8 = 6;

/// A whole rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleSpec {
    pub scope: RuleScope,
    pub when: Trigger,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<Condition>,
    pub then: Vec<RuleAction>,
    #[serde(default = "enabled")]
    pub enabled: bool,
    #[serde(default)]
    pub limits: RuleLimits,
    /// The recipe the rule started from, if any (its illustration and name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipe: Option<String>,
}

fn enabled() -> bool { true }

/// Which posts a rule looks at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleScope {
    /// One post only.
    Watch(PostId),
    /// Every post of the rule's network that meets the conditions.
    Matching,
}

/// Who did something.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Actor {
    /// The user, under any of their identities.
    Me,
    /// One agent.
    Agent(ProfileId),
    /// Any agent.
    AnyAgent,
    /// Anyone at all.
    Anyone,
}

/// When a rule runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    /// A post is written (any matching post only).
    Written,
    Replied { by: Actor },
    Quoted,
    Linked,
    /// A question is answered.
    Answered,
    Tagged { tag: String },
    StateChanged { to: EntryState },
    GardenReached { stage: Maturity },
    Filed { collection: String },
    Liked,
    Edited,
    /// Nobody has replied this many days after the post was written.
    Quiet { days: u32 },
    /// The post is this many days old.
    Aged { days: u32 },
    /// A moment arrives, once or again and again.
    At { moment: Timestamp, repeat: Option<Repeat> },
}

/// How often a timed rule comes round.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Repeat {
    Daily,
    Weekly,
    Monthly,
}

/// What kind of post a condition asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KindIs {
    Question,
    Todo,
    Feeling,
}

/// Something that must hold of the post (every one of them).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    Author(Actor),
    HasTag(String),
    Contains(String),
    Kind(KindIs),
    InCollection(String),
    State(EntryState),
    Garden(Maturity),
    OlderThan(u32),
    NewerThan(u32),
}

/// What a rule does, in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleAction {
    /// One agent, or any agent of the network, replies to the post.
    AskAgent { agent: Option<ProfileId> },
    /// A reply to the post from a template.
    Reply { text: String },
    /// A new post from a template.
    NewPost { text: String },
    AddTag { tag: String },
    File { collection: String },
    SetState { state: EntryState },
    /// Marks the user's question answered.
    MarkAnswered,
    SetGarden { stage: Maturity },
    AddToSeries { series: String },
    Archive,
    Notify { text: String },
    /// A to-do replying to the post, due in `days` days, so the user is reminded of it.
    SetReminder { days: u32 },
}

/// How often a rule may run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RuleLimits {
    pub per_hour: u8,
}

impl Default for RuleLimits {
    fn default() -> Self {
        Self { per_hour: DEFAULT_RUNS_PER_HOUR }
    }
}
