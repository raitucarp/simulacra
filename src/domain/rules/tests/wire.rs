use super::*;
use crate::domain::post::PostKind;

#[test]
fn a_rule_post_keeps_its_rule_in_kind_json_and_in_the_post_json() {
    let rule = spec(Trigger::Tagged { tag: "draft".into() }, vec![Condition::Author(Actor::Me)], vec![RuleAction::File { collection: "Drafts".into() }]);
    let kind = PostKind::Rule(Box::new(rule.clone()));
    assert_eq!(kind.key(), "rule");
    assert_eq!(PostKind::from_stored("rule", &kind.payload_json()), kind);
    let json = serde_json::to_string(&kind).expect("json");
    assert_eq!(serde_json::from_str::<PostKind>(&json).expect("back"), kind);
    assert_eq!(kind.rule(), Some(&rule));
}

#[test]
fn an_unreadable_rule_comes_back_switched_off_so_its_post_is_kept() {
    let kind = PostKind::from_stored("rule", "{not json");
    assert!(kind.rule().is_some_and(|rule| !rule.enabled && rule.then.is_empty()));
}

#[test]
fn a_run_round_trips_with_its_undo_steps() {
    let mut done = run("rule", Some("p"), "2026-12-01T12:00:00Z");
    done.undo = vec![UndoStep::Delete(id("w")), UndoStep::Unfile { post: id("p"), collection: "Drafts".into() }];
    let json = serde_json::to_string(&done).expect("json");
    assert_eq!(serde_json::from_str::<RuleRun>(&json).expect("back"), done);
    assert!(done.can_undo());
}
