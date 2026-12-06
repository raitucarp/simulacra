//! The "Then" side of the editor's chips: one choice per action kind, and the typed part of
//! each (a text, a tag, a collection, a series or a number of days).

use super::choices::{days_of, DEFAULT_DAYS};
use crate::domain::post::garden::Maturity;
use crate::domain::rules::RuleAction;
use crate::domain::symbols::EntryState;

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
        RuleAction::SetReminder { days: DEFAULT_DAYS },
    ]
}

/// The words an action's field shows, when it has one.
pub fn action_text(action: &RuleAction) -> Option<String> {
    match action {
        RuleAction::Reply { text } | RuleAction::NewPost { text } | RuleAction::Notify { text } => Some(text.clone()),
        RuleAction::AddTag { tag } => Some(tag.clone()),
        RuleAction::File { collection } => Some(collection.clone()),
        RuleAction::AddToSeries { series } => Some(series.clone()),
        RuleAction::SetReminder { days } => Some(days.to_string()),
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
        RuleAction::SetReminder { .. } => RuleAction::SetReminder { days: days_of(text)? },
        other => other.clone(),
    })
}
