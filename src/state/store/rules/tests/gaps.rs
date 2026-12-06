//! The pieces added after the first cut: a reminder as a dated to-do the heartbeat reminds of
//! (and undo takes back), pausing every rule on one post, and quoting a rule.

use super::{rule, settle};
use crate::domain::rules::{RuleAction, RuleScope, Trigger};
use crate::domain::PostId;
use crate::state::store::AppState;
use crate::state::{ThreadAnchor, ThreadDraft};
use jiff::{Timestamp, ToSpan};

#[test]
fn a_reminder_is_a_dated_to_do_the_heartbeat_reminds_of_and_undo_removes() {
    let mut state = AppState::new_in_memory();
    state.save_rule(rule(Trigger::Written, vec![], vec![RuleAction::SetReminder { days: 3 }]), "remind").expect("saved");
    let post = state.submit_post("Read the ^fri essay on #memory").expect("posted");
    let outcomes = settle(&mut state);
    let reply = state.posts.iter().find(|p| p.reply_to_id.as_ref() == Some(&post)).expect("a reminder").clone();
    assert_eq!(reply.content, "[ ] Read the fri essay on #memory ^+3d", "the post's ^ never reads as another due day");
    let today = crate::time::local_date(reply.created_at);
    assert!(state.remind_due(today.checked_add(2.days()).expect("a day")).expect("reminded").is_empty(), "not due yet");
    let due = state.remind_due(today.checked_add(3.days()).expect("a day")).expect("reminded");
    assert_eq!(due.iter().map(|r| r.post_id.clone()).collect::<Vec<_>>(), vec![reply.id.clone()]);
    state.undo_rule_run(&outcomes[0].run, Timestamp::now()).expect("undone");
    assert!(state.get_post(&reply.id).is_none(), "undo deletes the reminder");
}

#[test]
fn pausing_every_rule_on_a_post_leaves_other_rules_alone() {
    let mut state = AppState::new_in_memory();
    let post = state.submit_post("Watched").expect("posted");
    let watch = |state: &mut AppState, words: &str| state.save_rule(crate::domain::rules::RuleSpec { scope: RuleScope::Watch(post.clone()), ..rule(Trigger::Liked, vec![], vec![RuleAction::Archive]) }, words).expect("saved");
    let (first, second) = (watch(&mut state, "one"), watch(&mut state, "two"));
    let elsewhere = state.save_rule(rule(Trigger::Liked, vec![], vec![RuleAction::Archive]), "any").expect("saved");
    let enabled = |state: &AppState, id: &PostId| state.rules.get(id).and_then(|p| p.kind.rule().map(|s| s.enabled)).expect("a rule");
    assert_eq!(state.set_rules_on_post(&post, false).expect("paused"), 2);
    assert!(!enabled(&state, &first) && !enabled(&state, &second) && enabled(&state, &elsewhere));
    assert_eq!(state.set_rules_on_post(&post, false).expect("paused"), 0, "nothing left to pause");
    assert_eq!(state.set_rules_on_post(&post, true).expect("resumed"), 2);
}

#[test]
fn a_rule_can_be_quoted_and_its_quote_stays_on_the_timeline() {
    let mut state = AppState::new_in_memory();
    let id = state.save_rule(rule(Trigger::Liked, vec![], vec![RuleAction::Archive]), "When a post is liked, archive it").expect("saved");
    let anchor = ThreadAnchor { reply_to: None, quote_of: Some(id.clone()) };
    let quote = state.submit_thread(&[ThreadDraft::text("This rule keeps my stream tidy")], &anchor).expect("quoted").remove(0);
    assert_eq!(state.get_post(&quote).and_then(|p| p.quote_id.clone()), Some(id.clone()));
    assert!(state.get_post(&id).is_none(), "the rule itself stays off the timeline");
    let missing = ThreadAnchor { reply_to: Some(id), quote_of: None };
    assert!(state.submit_thread(&[ThreadDraft::text("a reply")], &missing).is_err(), "a rule is quoted, not replied to");
}
