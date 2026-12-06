//! Rules in the store: rule posts stay off the timeline, changes set rules off, chains and
//! hourly limits hold, waiting rules run once, undo takes a run back, agent replies a rule
//! asked for are marked as the rule's, and pausing stops everything.

mod gaps;

use super::ShellStep;
use crate::domain::rules::{Actor, Condition, RuleAction, RuleCause, RuleLimits, RuleScope, RuleSpec, Trigger, UndoStep, MAX_CHAIN};
use crate::domain::{Post, PostId};
use crate::state::store::AppState;
use jiff::Timestamp;

fn none(_: &PostId) -> Vec<String> {
    Vec::new()
}

pub(super) fn rule(when: Trigger, conditions: Vec<Condition>, then: Vec<RuleAction>) -> RuleSpec {
    RuleSpec { scope: RuleScope::Matching, when, conditions, then, enabled: true, limits: RuleLimits::default(), recipe: None }
}

pub(super) fn settle(state: &mut AppState) -> Vec<super::RuleOutcome> {
    state.settle_rules(Timestamp::now(), &none)
}

fn archived(state: &AppState, id: &PostId) -> bool {
    state.get_post(id).is_some_and(|post| post.lifecycle.is_archived())
}

#[test]
fn a_rule_post_is_kept_off_the_timeline() {
    let mut state = AppState::new_in_memory();
    let before = state.posts.len();
    let id = state.save_rule(rule(Trigger::Liked, vec![], vec![RuleAction::Archive]), "When a post is liked, archive it").expect("saved");
    assert_eq!(state.posts.len(), before);
    assert!(state.get_post(&id).is_none());
    assert_eq!(state.rules.get(&id).map(|post| post.content.as_str()), Some("When a post is liked, archive it"));
}

#[test]
fn a_tag_sets_off_its_rule_and_undo_takes_the_run_back() {
    let mut state = AppState::new_in_memory();
    state.save_rule(rule(Trigger::Tagged { tag: "temp".into() }, vec![Condition::Author(Actor::Me)], vec![RuleAction::Archive]), "archive #temp").expect("saved");
    let kept = state.submit_post("A keeper").expect("posted");
    let temp = state.submit_post("Scratch note #temp").expect("posted");
    let outcomes = settle(&mut state);
    assert_eq!(outcomes.len(), 1);
    assert!(archived(&state, &temp) && !archived(&state, &kept));
    let shell = state.undo_rule_run(&outcomes[0].run, Timestamp::now()).expect("undone");
    assert!(shell.is_empty() && !archived(&state, &temp));
    assert!(state.undo_rule_run(&outcomes[0].run, Timestamp::now()).is_err(), "once only");
}

#[test]
fn a_rule_writes_a_reply_from_its_template_marked_as_the_rules() {
    let mut state = AppState::new_in_memory();
    let id = state.save_rule(rule(Trigger::Written, vec![Condition::Contains("?".into())], vec![RuleAction::Reply { text: "Keep asking: {title}".into() }]), "reply").expect("saved");
    let question = state.submit_post("Is memory a place?").expect("posted");
    let outcomes = settle(&mut state);
    assert_eq!(outcomes.len(), 1);
    let reply = state.posts.iter().find(|post| post.reply_to_id.as_ref() == Some(&question)).expect("a reply");
    assert_eq!((reply.content.as_str(), reply.extras.by_rule.as_ref()), ("Keep asking: Is memory a place?", Some(&id)));
}

#[test]
fn a_chain_of_rules_stops_at_its_limit() {
    let mut state = AppState::new_in_memory();
    state.save_rule(rule(Trigger::Written, vec![Condition::Contains("ping".into())], vec![RuleAction::Reply { text: "pong".into() }]), "pong").expect("saved");
    state.save_rule(rule(Trigger::Written, vec![Condition::Contains("pong".into())], vec![RuleAction::Reply { text: "ping".into() }]), "ping").expect("saved");
    state.submit_post("ping").expect("posted");
    let outcomes = settle(&mut state);
    assert_eq!(outcomes.len(), usize::from(MAX_CHAIN));
    assert_eq!(outcomes.last().map(|o| o.cause.depth), Some(MAX_CHAIN));
    assert!(settle(&mut state).is_empty(), "nothing is left to run");
}

#[test]
fn a_rule_runs_at_most_its_hourly_limit() {
    let mut state = AppState::new_in_memory();
    state.save_rule(rule(Trigger::Liked, vec![], vec![RuleAction::Notify { text: "liked".into() }]), "notify").expect("saved");
    let post = state.submit_post("Likeable").expect("posted");
    for _ in 0..10 {
        state.toggle_like(&post);
        state.toggle_like(&post);
    }
    let outcomes = settle(&mut state);
    assert_eq!(outcomes.len(), usize::from(RuleLimits::default().per_hour));
    assert!(outcomes.iter().all(|o| o.shell == vec![ShellStep::Notify { text: "liked".into() }]));
}

#[test]
fn a_quiet_post_is_handed_to_an_agent_once() {
    let mut state = AppState::new_in_memory();
    state.save_rule(rule(Trigger::Quiet { days: 3 }, vec![Condition::Author(Actor::Me)], vec![RuleAction::AskAgent { agent: None }]), "nudge").expect("saved");
    let post = state.submit_post("Does anyone read this?").expect("posted");
    let tz = jiff::tz::TimeZone::UTC;
    let soon = Timestamp::now();
    assert!(state.tick_rules(soon, &tz, &none).is_empty());
    let later = crate::domain::rules::facts::after_days(soon, 4);
    let outcomes = state.tick_rules(later, &tz, &none);
    assert_eq!(outcomes.iter().map(|o| o.shell.clone()).collect::<Vec<_>>(), vec![vec![ShellStep::AskAgent { agent: None, post }]]);
    assert!(state.tick_rules(later, &tz, &none).is_empty(), "once per post");
}

#[test]
fn an_agent_reply_a_rule_asked_for_is_the_rules() {
    let mut state = AppState::new_in_memory();
    let rule_id = state.save_rule(rule(Trigger::Liked, vec![], vec![RuleAction::AskAgent { agent: None }]), "ask").expect("saved");
    let post = state.submit_post("Ask me").expect("posted");
    let agent = state.current_network_agents().first().map(|a| a.id.clone()).expect("an agent");
    state.rules.expect_reply(agent.clone(), post.clone(), RuleCause { rule: rule_id.clone(), depth: 1 });
    let reply = Post::create_with_attachments("post_agent_reply", state.active_network_id.clone(), agent, "An answer", None, None, Some(post), None, None).expect("reply");
    state.insert_reply_after_parent(reply).expect("inserted");
    let kept = state.get_post(&PostId::new("post_agent_reply")).expect("kept");
    assert_eq!(kept.extras.by_rule.as_ref(), Some(&rule_id));
}

#[test]
fn a_paused_or_switched_off_rule_does_nothing() {
    let mut state = AppState::new_in_memory();
    let id = state.save_rule(rule(Trigger::Tagged { tag: "temp".into() }, vec![], vec![RuleAction::Archive]), "archive").expect("saved");
    state.rules.set_paused(true);
    let one = state.submit_post("one #temp").expect("posted");
    assert!(settle(&mut state).is_empty() && !archived(&state, &one));
    state.rules.set_paused(false);
    state.set_rule_enabled(&id, false).expect("off");
    let two = state.submit_post("two #temp").expect("posted");
    assert!(settle(&mut state).is_empty() && !archived(&state, &two));
}

#[test]
fn adding_a_tag_is_a_new_version_that_undo_puts_back() {
    let mut state = AppState::new_in_memory();
    state.save_rule(rule(Trigger::Written, vec![Condition::Contains("essay".into())], vec![RuleAction::AddTag { tag: "#Writing".into() }]), "tag").expect("saved");
    let post = state.submit_post("An essay draft").expect("posted");
    let outcomes = settle(&mut state);
    assert_eq!(state.get_post(&post).map(|p| p.content.as_str()), Some("An essay draft #writing"));
    assert!(matches!(state.rules.log().all().last().map(|r| &r.undo[..]), Some([UndoStep::Text { .. }])));
    state.undo_rule_run(&outcomes[0].run, Timestamp::now()).expect("undone");
    assert_eq!(state.get_post(&post).map(|p| p.content.as_str()), Some("An essay draft"));
}

#[test]
fn editing_a_rule_keeps_it_off_the_timeline_and_deleting_it_forgets_its_runs() {
    let mut state = AppState::new_in_memory();
    let id = state.save_rule(rule(Trigger::Tagged { tag: "temp".into() }, vec![], vec![RuleAction::Archive]), "old words").expect("saved");
    state.submit_post("x #temp").expect("posted");
    settle(&mut state);
    let edited = rule(Trigger::Tagged { tag: "tmp".into() }, vec![], vec![RuleAction::Archive]);
    state.update_rule(&id, edited.clone(), "new words", Timestamp::now()).expect("edited");
    assert_eq!(state.rules.get(&id).and_then(|p| p.kind.rule()), Some(&edited));
    assert_eq!(state.post_revisions(&id).len(), 1, "the old version is kept");
    assert!(state.get_post(&id).is_none());
    state.delete_rule(&id).expect("deleted");
    assert!(state.rules.get(&id).is_none() && state.rules.log().all().is_empty());
}
