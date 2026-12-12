//! Asking before spending: when a confirm is due, what an accepted one allows, and the
//! request counts the confirm states.

use super::*;
use crate::domain::arena::debate::{Debate, DebateFormat, DebateSetup, Debater, Judge, Side};
use crate::domain::arena::lab::{CellAnswer, Experiment, Scenario, Stance, Variable};
use crate::domain::arena::ArenaId;
use crate::domain::ProfileId;

const ASK: AskRule = AskRule { ask: true, quiet_up_to: 0, left: None };
const DONT_ASK: AskRule = AskRule { ask: false, quiet_up_to: 0, left: None };

fn now() -> jiff::Timestamp {
    "2026-11-18T10:00:00Z".parse::<jiff::Timestamp>().expect("time")
}

fn n(requests: u32) -> SpendEstimate {
    SpendEstimate::requests(requests)
}

#[test]
fn a_fresh_session_asks_only_when_the_preference_is_on() {
    let consent = SpendConsent::default();
    assert!(consent.must_ask(ASK, &n(1)));
    assert!(!consent.must_ask(DONT_ASK, &n(1)));
    assert!(!consent.allows(true), "nothing may be charged before a confirm");
    assert!(consent.allows(false), "with the preference off every request may be charged");
}

#[test]
fn an_accepted_confirm_lets_its_action_start_once_and_send_what_it_stated() {
    let consent = SpendConsent::default().granted(&n(2), false);
    assert!(!consent.must_ask(ASK, &n(2)), "the action the confirm was for starts without asking again");
    let running = consent.proceeding(&n(2));
    assert!(running.must_ask(ASK, &n(1)), "the next action asks again");
    assert!(running.allows(true));
    let once = running.spent();
    assert!(once.allows(true));
    assert!(!once.spent().allows(true), "no more than the confirm stated");
}

#[test]
fn a_new_confirm_replaces_what_was_left_over() {
    let left = SpendConsent::default().granted(&n(5), false).proceeding(&n(5)).spent();
    let next = left.granted(&n(1), false).proceeding(&n(1)).spent();
    assert!(!next.allows(true), "earlier leftovers never add to a new confirm");
}

#[test]
fn remembering_a_choice_covers_actions_of_up_to_its_size_only() {
    let consent = SpendConsent::default().granted(&n(1), true).proceeding(&n(1)).spent();
    assert_eq!(consent.remembered(), 1);
    assert!(!consent.must_ask(ASK, &n(1)));
    assert!(consent.must_ask(ASK, &n(10)), "one tick on a one-request confirm never silences a debate");
    let quiet = consent.proceeding(&n(1));
    assert!(quiet.allows(true), "a quiet start is allowed what it states");
    assert!(!quiet.spent().allows(true));
    assert_eq!(consent.granted(&n(3), false).remembered(), 1, "a later confirm never forgets it");
}

#[test]
fn small_actions_run_quietly_unless_they_take_a_big_share_of_what_is_left() {
    let rule = AskRule { ask: true, quiet_up_to: 3, left: None };
    let consent = SpendConsent::default();
    assert!(!consent.must_ask(rule, &n(3)));
    assert!(consent.must_ask(rule, &n(4)));
    assert!(!consent.must_ask(AskRule { left: Some(12), ..rule }, &n(3)), "a quarter of what is left is fine");
    assert!(consent.must_ask(AskRule { left: Some(11), ..rule }, &n(3)), "more than a quarter asks");
}

#[test]
fn an_estimate_always_counts_at_least_one_request() {
    assert_eq!(SpendEstimate::requests(0).requests, 1);
    assert_eq!(SpendEstimate::one().requests, 1);
    assert_eq!(SpendEstimate::requests(7).requests, 7);
    let both = SpendEstimate::one().with_tokens(10).and(SpendEstimate::requests(2).with_tokens(5).with_model("m"));
    assert_eq!((both.requests, both.tokens, both.model.as_str()), (3, 15, "m"));
}

fn debate() -> Debate {
    let debaters = [("a", Side::For), ("b", Side::Against)].into_iter().map(|(id, side)| Debater { agent: ProfileId::new(id), side }).collect();
    let setup = DebateSetup { motion: "Cities should ban private cars".into(), source_post: None, debaters, format: DebateFormat::Oxford, rounds: 1, moderator: None, judge: Judge::GlobalModel };
    Debate::new(ArenaId::new("d"), setup, now())
}

#[test]
fn a_debate_counts_its_open_slots_the_judging_and_one_update_per_debater() {
    let fresh = debate();
    let slots = fresh.total_turns() as u32;
    assert_eq!(debate_requests(&fresh), slots + 2 + 2);
    let spoken = fresh.with_turn("An opening.", now());
    assert_eq!(debate_requests(&spoken), slots - 1 + 2 + 2);
    let all = (0..slots).fold(fresh, |debate, _| debate.with_turn("A turn.", now()));
    assert_eq!(debate_requests(&all), 2 + 2, "only the judging and the updates are left");
}

fn experiment() -> Experiment {
    let means = Variable { name: "Means".into(), values: vec!["lever".into(), "push".into()] };
    let scenario = Scenario { title: "Trolley".into(), premise: "A runaway trolley.".into(), variables: vec![means], question: "Do you act?".into() };
    Experiment::new(ArenaId::new("x"), scenario, vec![ProfileId::new("a"), ProfileId::new("b")], None, now())
}

#[test]
fn an_experiment_counts_its_unanswered_cells_and_one_update_per_agent() {
    let fresh = experiment();
    assert_eq!(experiment_requests(&fresh), 2 * 2 + 2);
    let answer = |agent: &str, cell| CellAnswer { agent: ProfileId::new(agent), cell, stance: Stance::Yes, verdict: "v".into(), reasoning: String::new() };
    let one = fresh.with_answer(answer("a", 0), now());
    assert_eq!(experiment_requests(&one), 3 + 2);
    let done = [("b", 0), ("a", 1), ("b", 1)].into_iter().fold(one, |e, (agent, cell)| e.with_answer(answer(agent, cell), now()));
    assert_eq!(experiment_requests(&done), 0, "a finished grid sends nothing");
}

#[test]
fn a_debate_preview_counts_every_request_and_its_tokens() {
    let setup = debate().setup;
    let estimate = debate_estimate(&setup);
    assert_eq!(estimate.requests, debate_requests(&debate()));
    assert!(estimate.tokens > estimate.requests * crate::domain::arena::debate::TURN_ANSWER_TOKENS / 2, "every turn's dossier and answer is counted");
}
