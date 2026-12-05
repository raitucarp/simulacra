use super::*;
use crate::domain::symbols::EntryState;

fn rule_of<'a>(rule: &'a PostId, network: &'a NetworkId, spec: &'a RuleSpec) -> Rule<'a> {
    Rule { id: rule, network, written: at("2026-11-01T00:00:00Z"), spec }
}

#[test]
fn a_reply_from_an_agent_sets_off_a_rule_on_agent_replies_but_mine_does_not() {
    let spec = spec(Trigger::Replied { by: Actor::AnyAgent }, vec![Condition::Author(Actor::Me)], vec![RuleAction::SetState { state: EntryState::Done }]);
    let (rule, network, log) = (id("rule"), net(), RunLog::default());
    let rule = rule_of(&rule, &network, &spec);
    let mine = facts(ActorKind::Me, "What is virtue?");
    assert!(rule.fires(&event(Happening::Replied, "p", agent("spinoza")), &mine, &log));
    assert!(!rule.fires(&event(Happening::Replied, "p", ActorKind::Me), &mine, &log));
    assert!(!rule.fires(&event(Happening::Replied, "p", agent("spinoza")), &facts(agent("hume"), "x"), &log), "the post is not mine");
}

#[test]
fn tags_match_without_case_or_hash_and_conditions_all_must_hold() {
    let spec = spec(Trigger::Tagged { tag: "#Draft".into() }, vec![Condition::Contains("essay".into())], vec![RuleAction::Archive]);
    let (rule, network, log) = (id("rule"), net(), RunLog::default());
    let rule = rule_of(&rule, &network, &spec);
    let post = facts(ActorKind::Me, "An Essay on time #draft");
    assert!(rule.fires(&event(Happening::Tagged("draft".into()), "p", ActorKind::Me), &post, &log));
    assert!(!rule.fires(&event(Happening::Tagged("drafts".into()), "p", ActorKind::Me), &post, &log));
    assert!(!rule.fires(&event(Happening::Tagged("draft".into()), "p", ActorKind::Me), &facts(ActorKind::Me, "a note #draft"), &log));
}

#[test]
fn a_watched_post_rule_looks_at_that_post_only_and_never_at_writing() {
    let mut watch = spec(Trigger::Quoted, vec![], vec![]);
    watch.scope = RuleScope::Watch(id("p"));
    let (rule, network, log) = (id("rule"), net(), RunLog::default());
    let rule = rule_of(&rule, &network, &watch);
    let post = facts(ActorKind::Me, "x");
    assert!(rule.fires(&event(Happening::Quoted, "p", agent("a")), &post, &log));
    assert!(!rule.fires(&event(Happening::Quoted, "other", agent("a")), &post, &log));
    let written = RuleSpec { when: Trigger::Written, ..watch };
    assert!(!rule_of(&id("rule"), &net(), &written).covers(&id("p"), &net()));
}

#[test]
fn a_rule_on_every_post_stays_in_its_network_and_a_switched_off_rule_never_runs() {
    let mut every = spec(Trigger::Liked, vec![], vec![]);
    let (rule, network, other, log) = (id("rule"), net(), NetworkId::new("other"), RunLog::default());
    let mut liked = event(Happening::Liked, "p", ActorKind::Me);
    assert!(rule_of(&rule, &network, &every).fires(&liked, &facts(ActorKind::Me, "x"), &log));
    liked.network = other;
    assert!(!rule_of(&rule, &network, &every).fires(&liked, &facts(ActorKind::Me, "x"), &log));
    every.enabled = false;
    assert!(!rule_of(&rule, &network, &every).fires(&event(Happening::Liked, "p", ActorKind::Me), &facts(ActorKind::Me, "x"), &log));
}

#[test]
fn a_rule_never_runs_for_its_own_change_and_chains_stop_at_the_limit() {
    let spec = spec(Trigger::Edited, vec![], vec![]);
    let (rule, network, log) = (id("rule"), net(), RunLog::default());
    let rule = rule_of(&rule, &network, &spec);
    let post = facts(ActorKind::Me, "x");
    let mut edited = event(Happening::Edited, "p", ActorKind::Me);
    edited.cause = Some(RuleCause { rule: id("rule"), depth: 1 });
    assert!(!rule.fires(&edited, &post, &log), "its own change");
    edited.cause = Some(RuleCause { rule: id("other"), depth: 1 });
    assert!(rule.fires(&edited, &post, &log));
    assert_eq!(edited.next_cause(&id("rule")).depth, 2);
    edited.cause = Some(RuleCause { rule: id("other"), depth: MAX_CHAIN });
    assert!(!rule.fires(&edited, &post, &log), "past the chain limit");
    assert_eq!(event(Happening::Edited, "p", ActorKind::Me).next_cause(&id("rule")).depth, 1);
}

#[test]
fn a_rule_runs_at_most_its_limit_in_an_hour() {
    let mut limited = spec(Trigger::Liked, vec![], vec![]);
    limited.limits.per_hour = 2;
    let (rule, network) = (id("rule"), net());
    let rule = rule_of(&rule, &network, &limited);
    let post = facts(ActorKind::Me, "x");
    let liked = event(Happening::Liked, "p", ActorKind::Me);
    let mut log = RunLog::new(vec![run("rule", Some("p"), "2026-12-01T11:30:00Z")]);
    assert!(rule.fires(&liked, &post, &log));
    log.push(run("rule", Some("q"), "2026-12-01T11:50:00Z"));
    assert!(!rule.fires(&liked, &post, &log), "two runs within the hour");
    let later = PostEvent { at: at("2026-12-01T12:40:00Z"), ..liked };
    assert!(rule.fires(&later, &post, &log), "the first run is over an hour old");
}

#[test]
fn every_recipe_makes_a_rule_on_every_post_that_names_its_recipe() {
    let tz = jiff::tz::TimeZone::UTC;
    for recipe in RecipeKey::ALL {
        let spec = recipe.spec(&|word| format!("{word}!"), at("2026-12-02T10:00:00Z"), &tz);
        assert_eq!(spec.scope, RuleScope::Matching);
        assert_eq!(spec.recipe.as_deref(), Some(recipe.key()));
        assert!(!spec.then.is_empty(), "{recipe:?} does something");
    }
    let weekly = RecipeKey::WeeklyReview.spec(&|w| w.to_string(), at("2026-12-02T10:00:00Z"), &tz);
    assert_eq!(weekly.when, Trigger::At { moment: at("2026-12-07T09:00:00Z"), repeat: Some(Repeat::Weekly) }, "next Monday at nine");
}
