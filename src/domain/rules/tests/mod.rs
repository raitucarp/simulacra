mod evaluate;
mod timed;
mod wire;

use super::*;
use crate::domain::{NetworkId, PostId, ProfileId};
use jiff::Timestamp;

pub(super) fn at(text: &str) -> Timestamp {
    text.parse().expect("timestamp")
}

pub(super) fn id(text: &str) -> PostId {
    PostId::new(text)
}

pub(super) fn net() -> NetworkId {
    NetworkId::new("net")
}

pub(super) fn spec(when: Trigger, conditions: Vec<Condition>, then: Vec<RuleAction>) -> RuleSpec {
    RuleSpec { scope: RuleScope::Matching, when, conditions, then, enabled: true, limits: RuleLimits::default(), recipe: None }
}

pub(super) fn facts(author: ActorKind, text: &str) -> PostFacts {
    PostFacts {
        author,
        tags: crate::domain::Post::parse_hashtags(text).iter().map(|tag| plain_tag(tag)).collect(),
        text: text.to_lowercase(),
        kinds: Vec::new(),
        collections: Vec::new(),
        state: None,
        garden: None,
        written: at("2026-12-01T10:00:00Z"),
        replies: 0,
    }
}

pub(super) fn event(happening: Happening, post: &str, actor: ActorKind) -> PostEvent {
    PostEvent { happening, post: id(post), network: net(), actor, cause: None, at: at("2026-12-01T12:00:00Z") }
}

pub(super) fn agent(name: &str) -> ActorKind {
    ActorKind::Agent(ProfileId::new(name))
}

pub(super) fn run(rule: &str, post: Option<&str>, at_text: &str) -> RuleRun {
    RuleRun { id: format!("{rule}@{at_text}"), rule: id(rule), post: post.map(id), at: at(at_text), happening: Happening::Timed, done: Vec::new(), skipped: Vec::new(), undo: Vec::new(), undone: false }
}
