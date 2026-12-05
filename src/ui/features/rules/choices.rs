//! What the editor's chips offer, and the typed part of each choice: a tag, a collection, a
//! number of days, a text or a date and time. The chips pick the kind; a field beside a chip
//! holds the words, read back into the rule when it is previewed, tried or saved.

use crate::domain::post::garden::Maturity;
use crate::domain::rules::{Actor, Condition, KindIs, RuleAction, Trigger};
use crate::domain::symbols::EntryState;
use jiff::Timestamp;

/// The days a new "no reply in" or "older than" choice starts with.
const DEFAULT_DAYS: u32 = 3;
/// How a date and time is typed: "2026-12-07 09:00".
const MOMENT_FORMAT: &str = "%Y-%m-%d %H:%M";

/// One choice per trigger kind, in menu order (the timed one last).
pub fn triggers(now: Timestamp) -> Vec<Trigger> {
    vec![
        Trigger::Written, Trigger::Replied { by: Actor::AnyAgent }, Trigger::Quoted, Trigger::Linked, Trigger::Answered,
        Trigger::Tagged { tag: String::new() },
        Trigger::StateChanged { to: EntryState::Done },
        Trigger::GardenReached { stage: Maturity::Evergreen },
        Trigger::Filed { collection: String::new() },
        Trigger::Liked, Trigger::Edited,
        Trigger::Quiet { days: DEFAULT_DAYS },
        Trigger::Aged { days: DEFAULT_DAYS },
        Trigger::At { moment: now, repeat: None },
    ]
}

/// One choice per condition kind, in menu order.
pub fn conditions() -> Vec<Condition> {
    vec![
        Condition::Author(Actor::Me),
        Condition::HasTag(String::new()),
        Condition::Contains(String::new()),
        Condition::Kind(KindIs::Question),
        Condition::InCollection(String::new()),
        Condition::State(EntryState::Open),
        Condition::Garden(Maturity::Seed),
        Condition::OlderThan(DEFAULT_DAYS),
        Condition::NewerThan(DEFAULT_DAYS),
    ]
}

/// One choice per action kind, in menu order.
pub fn actions() -> Vec<RuleAction> {
    vec![
        RuleAction::AskAgent { agent: None },
        RuleAction::Reply { text: String::new() },
        RuleAction::NewPost { text: String::new() },
        RuleAction::AddTag { tag: String::new() },
        RuleAction::File { collection: String::new() },
        RuleAction::SetState { state: EntryState::Done },
        RuleAction::MarkAnswered, RuleAction::SetGarden { stage: Maturity::Evergreen },
        RuleAction::AddToSeries { series: String::new() },
        RuleAction::Archive,
        RuleAction::Notify { text: String::new() },
    ]
}

/// Whether two choices are the same kind (whatever their values).
pub fn same_kind<T>(a: &T, b: &T) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}

fn moment_text(moment: Timestamp) -> String {
    crate::time::local(moment).strftime(MOMENT_FORMAT).to_string()
}

/// A typed date and time, in the computer's time zone.
pub fn parse_moment(text: &str) -> Option<Timestamp> {
    let civil = jiff::civil::DateTime::strptime(MOMENT_FORMAT, text.trim()).ok()?;
    civil.to_zoned_datetime(jiff::tz::TimeZone::system()).ok().map(|zoned| zoned.timestamp())
}

fn days_of(text: &str) -> Option<u32> {
    text.trim().parse::<u32>().ok().filter(|days| *days > 0)
}

/// The words a trigger's field shows, when it has one.
pub fn trigger_text(when: &Trigger) -> Option<String> {
    match when {
        Trigger::Tagged { tag } => Some(tag.clone()),
        Trigger::Filed { collection } => Some(collection.clone()),
        Trigger::Quiet { days } | Trigger::Aged { days } => Some(days.to_string()),
        Trigger::At { moment, .. } => Some(moment_text(*moment)),
        _ => None,
    }
}

/// `when` with its field's words read in; `None` when they do not make sense.
pub fn with_trigger_text(when: &Trigger, text: &str) -> Option<Trigger> {
    let words = text.trim().to_string();
    Some(match when {
        Trigger::Tagged { .. } => Trigger::Tagged { tag: Some(words).filter(|w| !w.is_empty())? },
        Trigger::Filed { .. } => Trigger::Filed { collection: Some(words).filter(|w| !w.is_empty())? },
        Trigger::Quiet { .. } => Trigger::Quiet { days: days_of(text)? },
        Trigger::Aged { .. } => Trigger::Aged { days: days_of(text)? },
        Trigger::At { repeat, .. } => Trigger::At { moment: parse_moment(text)?, repeat: *repeat },
        other => other.clone(),
    })
}

/// The words a condition's field shows, when it has one.
pub fn condition_text(condition: &Condition) -> Option<String> {
    match condition {
        Condition::HasTag(words) | Condition::Contains(words) | Condition::InCollection(words) => Some(words.clone()),
        Condition::OlderThan(days) | Condition::NewerThan(days) => Some(days.to_string()),
        _ => None,
    }
}

/// `condition` with its field's words read in; `None` when they do not make sense.
pub fn with_condition_text(condition: &Condition, text: &str) -> Option<Condition> {
    let words = Some(text.trim().to_string()).filter(|w| !w.is_empty());
    Some(match condition {
        Condition::HasTag(_) => Condition::HasTag(words?),
        Condition::Contains(_) => Condition::Contains(words?),
        Condition::InCollection(_) => Condition::InCollection(words?),
        Condition::OlderThan(_) => Condition::OlderThan(days_of(text)?),
        Condition::NewerThan(_) => Condition::NewerThan(days_of(text)?),
        other => other.clone(),
    })
}

/// The words an action's field shows, when it has one.
pub fn action_text(action: &RuleAction) -> Option<String> {
    match action {
        RuleAction::Reply { text } | RuleAction::NewPost { text } | RuleAction::Notify { text } => Some(text.clone()),
        RuleAction::AddTag { tag } => Some(tag.clone()),
        RuleAction::File { collection } => Some(collection.clone()),
        RuleAction::AddToSeries { series } => Some(series.clone()),
        _ => None,
    }
}

/// `action` with its field's words read in; `None` when they are missing.
pub fn with_action_text(action: &RuleAction, text: &str) -> Option<RuleAction> {
    let words = Some(text.trim().to_string()).filter(|w| !w.is_empty());
    Some(match action {
        RuleAction::Reply { .. } => RuleAction::Reply { text: words? },
        RuleAction::NewPost { .. } => RuleAction::NewPost { text: words? },
        RuleAction::Notify { .. } => RuleAction::Notify { text: words? },
        RuleAction::AddTag { .. } => RuleAction::AddTag { tag: words? },
        RuleAction::File { .. } => RuleAction::File { collection: words? },
        RuleAction::AddToSeries { .. } => RuleAction::AddToSeries { series: words? },
        other => other.clone(),
    })
}
