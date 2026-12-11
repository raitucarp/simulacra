use super::choices::{action_text, actions, conditions, parse_moment, trigger_text, triggers, with_action_text, with_condition_text, with_trigger_text};
use super::labels::{action_key, condition_key, trigger_key};
use super::values::{action_values, condition_values, trigger_values};
use crate::domain::rules::{Condition, RuleAction, Trigger};
use crate::domain::ProfileId;
use jiff::Timestamp;
use std::collections::BTreeSet;

#[test]
fn every_kind_is_offered_once() {
    let now = Timestamp::UNIX_EPOCH;
    assert_eq!(triggers(now).iter().map(trigger_key).collect::<BTreeSet<_>>().len(), triggers(now).len());
    assert_eq!(conditions().iter().map(condition_key).collect::<BTreeSet<_>>().len(), conditions().len());
    assert_eq!(actions().iter().map(action_key).collect::<BTreeSet<_>>().len(), actions().len());
}

#[test]
fn typed_words_fill_in_the_choice() {
    assert_eq!(with_trigger_text(&Trigger::Tagged { tag: String::new() }, " draft "), Some(Trigger::Tagged { tag: "draft".into() }));
    assert_eq!(with_trigger_text(&Trigger::Quiet { days: 3 }, "5"), Some(Trigger::Quiet { days: 5 }));
    assert_eq!(with_trigger_text(&Trigger::Quiet { days: 3 }, "0"), None, "no reply in 0 days makes no sense");
    assert_eq!(with_trigger_text(&Trigger::Tagged { tag: String::new() }, "  "), None);
    assert_eq!(with_trigger_text(&Trigger::Quoted, "anything"), Some(Trigger::Quoted));
    assert_eq!(with_condition_text(&Condition::OlderThan(3), "x"), None);
    assert_eq!(with_condition_text(&Condition::Contains(String::new()), "idea"), Some(Condition::Contains("idea".into())));
    assert_eq!(with_action_text(&RuleAction::File { collection: String::new() }, "Drafts"), Some(RuleAction::File { collection: "Drafts".into() }));
    assert_eq!(with_action_text(&RuleAction::Archive, ""), Some(RuleAction::Archive));
}

#[test]
fn a_typed_moment_reads_back_as_typed() {
    let moment = parse_moment("2026-12-07 09:00").expect("a date and time");
    let when = Trigger::At { moment, repeat: None };
    assert_eq!(trigger_text(&when).as_deref(), Some("2026-12-07 09:00"));
    assert_eq!(parse_moment("next monday"), None);
    assert_eq!(action_text(&RuleAction::MarkAnswered), None);
}

#[test]
fn listed_values_keep_the_rest_of_the_choice() {
    let agent = ProfileId::new("agent-1");
    let moment = Timestamp::UNIX_EPOCH;
    let repeats = trigger_values(&Trigger::At { moment, repeat: None }, &[]);
    assert_eq!(repeats.len(), 4);
    assert!(repeats.iter().all(|when| matches!(when, Trigger::At { moment: m, .. } if *m == moment)));
    assert_eq!(condition_values(&Condition::Author(crate::domain::rules::Actor::Me), std::slice::from_ref(&agent)).len(), 4, "me, any agent, anyone and the agent");
    assert_eq!(action_values(&RuleAction::AskAgent { agent: None }, std::slice::from_ref(&agent)).len(), 2);
    assert!(trigger_values(&Trigger::Quoted, &[agent]).is_empty());
}

#[test]
fn a_reminder_reads_its_days_from_the_field() {
    let remind = RuleAction::SetReminder { days: 3 };
    assert!(actions().contains(&remind), "offered with three days");
    assert_eq!(action_text(&remind).as_deref(), Some("3"));
    assert_eq!(with_action_text(&remind, " 7 "), Some(RuleAction::SetReminder { days: 7 }));
    assert_eq!(with_action_text(&remind, "0"), None, "a reminder in no days makes no sense");
    assert_eq!(action_key(&remind), "remind");
}

#[test]
fn a_rules_menu_opens_its_version_history() {
    use super::list::RuleRow;
    use super::RulesAction;
    use crate::domain::PostId;
    let row = RuleRow { id: PostId::new("rule"), sentence: "When a post is liked, archive it".into(), enabled: true, last_ran: None, runs: 0, watched: None, shown: false, own_runs: Vec::new(), filed: Vec::new(), ai: false };
    let on_event: RulesAction = std::rc::Rc::new(|_, _, _| {});
    let menu = super::rule_menu::rule_menu(&row, &[], &on_event);
    let ids: Vec<String> = menu.entries().map(|entry| entry.id().to_string()).collect();
    assert_eq!(&ids[..3], ["rule.edit", "rule.quote", "rule.history"]);
    assert!(crate::ui::menus::rules::violations(&menu).is_empty(), "{:?}", crate::ui::menus::rules::violations(&menu));
}
