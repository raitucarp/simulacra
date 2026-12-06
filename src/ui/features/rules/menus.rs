//! The menus behind the editor's chips: which kind of trigger, condition or action, and
//! which value from a list (who, which state, which stage, how often, which agent).

use super::choices::{actions, conditions, same_kind, triggers};
use super::labels::{action_label, action_key, condition_key, condition_label, trigger_key, trigger_label};
use super::{send, DraftEvent, RulesAction, RulesEvent};
use crate::domain::rules::{Condition, RuleAction, Trigger};
use crate::ui::menus::{MenuItem, MenuSection, MenuSpec, MenuText};
use jiff::Timestamp;

const TRIGGER_SECTIONS: [&str; 3] = ["rules.menu.post", "rules.menu.change", "rules.menu.time"];
const ACTION_SECTIONS: [&str; 2] = ["rules.menu.write", "rules.menu.organize"];

fn item(id: String, label: String, checked: bool, event: DraftEvent, on_event: &RulesAction) -> MenuItem {
    MenuItem::new(id, MenuText::plain(label)).checked(checked).on_click(send(on_event, RulesEvent::Draft(event)))
}

fn trigger_section(when: &Trigger) -> usize {
    match when {
        Trigger::Tagged { .. } | Trigger::StateChanged { .. } | Trigger::GardenReached { .. } | Trigger::Filed { .. } => 1,
        Trigger::Quiet { .. } | Trigger::Aged { .. } | Trigger::At { .. } => 2,
        _ => 0,
    }
}

fn action_section(action: &RuleAction) -> usize {
    match action {
        RuleAction::AskAgent { .. } | RuleAction::Reply { .. } | RuleAction::NewPost { .. } | RuleAction::Notify { .. } | RuleAction::SetReminder { .. } => 0,
        _ => 1,
    }
}

/// What can set the rule off; a rule on one post cannot wait for a new post.
pub fn trigger_menu(current: &Trigger, on_one_post: bool, now: Timestamp, on_event: &RulesAction) -> MenuSpec {
    let offered: Vec<Trigger> = triggers(now).into_iter().filter(|when| !(on_one_post && *when == Trigger::Written)).collect();
    TRIGGER_SECTIONS.iter().enumerate().fold(MenuSpec::new(), |spec, (n, label)| {
        let items = offered.iter().filter(|when| trigger_section(when) == n).map(|when| item(format!("rule.when.{}", trigger_key(when)), trigger_label(when), same_kind(current, when), DraftEvent::When(when.clone()), on_event));
        spec.section(MenuSection::labelled(label).entries(items))
    })
}

/// The conditions, ticking `current`'s kind; `event` says where the pick goes.
pub fn condition_menu(current: Option<&Condition>, event: impl Fn(Condition) -> DraftEvent, on_event: &RulesAction) -> MenuSpec {
    let items = conditions().into_iter().map(|c| {
        let checked = current.is_some_and(|current| same_kind(current, &c));
        item(format!("rule.if.{}", condition_key(&c)), condition_label(&c), checked, event(c), on_event)
    });
    MenuSpec::of(items)
}

/// The actions in two sections, ticking `current`'s kind.
pub fn action_menu(current: Option<&RuleAction>, event: impl Fn(RuleAction) -> DraftEvent, on_event: &RulesAction) -> MenuSpec {
    let offered = actions();
    ACTION_SECTIONS.iter().enumerate().fold(MenuSpec::new(), |spec, (n, label)| {
        let items = offered.iter().filter(|a| action_section(a) == n).map(|a| {
            let checked = current.is_some_and(|current| same_kind(current, a));
            item(format!("rule.then.{}", action_key(a)), action_label(a), checked, event(a.clone()), on_event)
        });
        spec.section(MenuSection::labelled(label).entries(items))
    })
}

/// A list of values, ticking `current`.
pub fn value_menu<T: PartialEq>(id: &str, values: Vec<T>, current: &T, label: impl Fn(&T) -> String, event: impl Fn(T) -> DraftEvent, on_event: &RulesAction) -> MenuSpec {
    let items = values.into_iter().enumerate().map(|(n, value)| item(format!("{id}.{n}"), label(&value), value == *current, event(value), on_event)).collect::<Vec<_>>();
    MenuSpec::of(items).scrollable()
}
