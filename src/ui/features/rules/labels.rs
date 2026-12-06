//! The short names on the editor's chips ("Gets a reply", "Has a tag", "File it"), and the
//! name of a choice's value (who, which state, which stage, how often).

use super::sentence::{actor, stage_name, state_name, Names};
use crate::domain::rules::{Condition, KindIs, Repeat, RuleAction, Trigger};
use rust_i18n::t;

fn named(group: &str, key: &str) -> String {
    crate::ui::features::data::tr(&format!("rules.choice.{group}.{key}"))
}

/// The key of a trigger's kind.
pub fn trigger_key(when: &Trigger) -> &'static str {
    match when {
        Trigger::Written => "written",
        Trigger::Replied { .. } => "replied",
        Trigger::Quoted => "quoted",
        Trigger::Linked => "linked",
        Trigger::Answered => "answered",
        Trigger::Tagged { .. } => "tagged",
        Trigger::StateChanged { .. } => "state",
        Trigger::GardenReached { .. } => "garden",
        Trigger::Filed { .. } => "filed",
        Trigger::Liked => "liked",
        Trigger::Edited => "edited",
        Trigger::Quiet { .. } => "quiet",
        Trigger::Aged { .. } => "aged",
        Trigger::At { .. } => "at",
    }
}

/// The key of a condition's kind.
pub fn condition_key(condition: &Condition) -> &'static str {
    match condition {
        Condition::Author(_) => "author",
        Condition::HasTag(_) => "tag",
        Condition::Contains(_) => "contains",
        Condition::Kind(_) => "kind",
        Condition::InCollection(_) => "collection",
        Condition::State(_) => "state",
        Condition::Garden(_) => "garden",
        Condition::OlderThan(_) => "older",
        Condition::NewerThan(_) => "newer",
    }
}

/// The key of an action's kind.
pub fn action_key(action: &RuleAction) -> &'static str {
    match action {
        RuleAction::AskAgent { .. } => "ask",
        RuleAction::Reply { .. } => "reply",
        RuleAction::NewPost { .. } => "new_post",
        RuleAction::AddTag { .. } => "tag",
        RuleAction::File { .. } => "file",
        RuleAction::SetState { .. } => "state",
        RuleAction::MarkAnswered => "answered",
        RuleAction::SetGarden { .. } => "garden",
        RuleAction::AddToSeries { .. } => "series",
        RuleAction::Archive => "archive",
        RuleAction::Notify { .. } => "notify",
        RuleAction::SetReminder { .. } => "remind",
    }
}

pub fn trigger_label(when: &Trigger) -> String {
    named("when", trigger_key(when))
}

pub fn condition_label(condition: &Condition) -> String {
    named("if", condition_key(condition))
}

pub fn action_label(action: &RuleAction) -> String {
    named("then", action_key(action))
}

pub fn kind_label(kind: KindIs) -> String {
    let key = match kind {
        KindIs::Question => "question",
        KindIs::Todo => "todo",
        KindIs::Feeling => "feeling",
    };
    named("kind", key)
}

pub fn repeat_label(repeat: Option<Repeat>) -> String {
    let key = match repeat {
        None => "once",
        Some(Repeat::Daily) => "daily",
        Some(Repeat::Weekly) => "weekly",
        Some(Repeat::Monthly) => "monthly",
    };
    named("repeat", key)
}

/// The name of a trigger's value, when it has one picked from a list.
pub fn trigger_value(names: &Names, when: &Trigger) -> Option<String> {
    match when {
        Trigger::Replied { by } => Some(actor(names, by)),
        Trigger::StateChanged { to } => Some(state_name(*to)),
        Trigger::GardenReached { stage } => Some(stage_name(*stage)),
        Trigger::At { repeat, .. } => Some(repeat_label(*repeat)),
        _ => None,
    }
}

/// The name of a condition's value, when it has one picked from a list.
pub fn condition_value(names: &Names, condition: &Condition) -> Option<String> {
    match condition {
        Condition::Author(who) => Some(actor(names, who)),
        Condition::Kind(kind) => Some(kind_label(*kind)),
        Condition::State(state) => Some(state_name(*state)),
        Condition::Garden(stage) => Some(stage_name(*stage)),
        _ => None,
    }
}

/// The name of an action's value, when it has one picked from a list.
pub fn action_value(names: &Names, action: &RuleAction) -> Option<String> {
    match action {
        RuleAction::AskAgent { agent: None } => Some(t!("rules.who.any_agent").to_string()),
        RuleAction::AskAgent { agent: Some(id) } => Some(names(id)),
        RuleAction::SetState { state } => Some(state_name(*state)),
        RuleAction::SetGarden { stage } => Some(stage_name(*stage)),
        _ => None,
    }
}
