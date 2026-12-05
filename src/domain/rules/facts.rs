//! What a rule's conditions can see of a post, and whether a condition holds.

use super::event::ActorKind;
use super::spec::{Actor, Condition, KindIs};
use crate::domain::post::garden::Maturity;
use crate::domain::symbols::EntryState;
use jiff::{SignedDuration, Timestamp};

const SECONDS_PER_DAY: i64 = 86_400;

/// The facts of one post.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostFacts {
    pub author: ActorKind,
    /// Its tags, lower case, without `#`.
    pub tags: Vec<String>,
    /// Its text, lower case.
    pub text: String,
    pub kinds: Vec<KindIs>,
    /// The names of the collections it is filed in.
    pub collections: Vec<String>,
    pub state: Option<EntryState>,
    pub garden: Option<Maturity>,
    pub written: Timestamp,
    pub replies: usize,
}

/// `tag` as compared: lower case, without `#` or spaces.
pub fn plain_tag(tag: &str) -> String {
    tag.trim().trim_start_matches('#').to_lowercase()
}

/// Whether `actor` is who `wanted` asks for.
pub fn actor_is(wanted: &Actor, actor: &ActorKind) -> bool {
    match (wanted, actor) {
        (Actor::Anyone, _) | (Actor::Me, ActorKind::Me) | (Actor::AnyAgent, ActorKind::Agent(_)) => true,
        (Actor::Agent(want), ActorKind::Agent(id)) => want == id,
        _ => false,
    }
}

/// Whole days from `written` to `now`.
pub fn age_days(written: Timestamp, now: Timestamp) -> i64 {
    now.duration_since(written).as_secs().div_euclid(SECONDS_PER_DAY)
}

/// The moment a post written at `written` is `days` days old.
pub fn after_days(written: Timestamp, days: u32) -> Timestamp {
    written.saturating_add(SignedDuration::from_secs(i64::from(days) * SECONDS_PER_DAY)).unwrap_or(written)
}

fn named(names: &[String], name: &str) -> bool {
    names.iter().any(|n| n.trim().eq_ignore_ascii_case(name.trim()))
}

impl PostFacts {
    /// Whether `condition` holds at `now`.
    pub fn meets(&self, condition: &Condition, now: Timestamp) -> bool {
        match condition {
            Condition::Author(actor) => actor_is(actor, &self.author),
            Condition::HasTag(tag) => self.tags.contains(&plain_tag(tag)),
            Condition::Contains(words) => self.text.contains(&words.trim().to_lowercase()),
            Condition::Kind(kind) => self.kinds.contains(kind),
            Condition::InCollection(name) => named(&self.collections, name),
            Condition::State(state) => self.state == Some(*state),
            Condition::Garden(stage) => self.garden == Some(*stage),
            Condition::OlderThan(days) => age_days(self.written, now) >= i64::from(*days),
            Condition::NewerThan(days) => age_days(self.written, now) < i64::from(*days),
        }
    }

    /// Whether every one of `conditions` holds at `now`.
    pub fn meets_all(&self, conditions: &[Condition], now: Timestamp) -> bool {
        conditions.iter().all(|condition| self.meets(condition, now))
    }
}
