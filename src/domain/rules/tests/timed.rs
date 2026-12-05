use super::*;
use crate::domain::rules::timed::next_round;
use jiff::tz::TimeZone;

fn rule_of<'a>(rule: &'a PostId, network: &'a NetworkId, spec: &'a RuleSpec) -> Rule<'a> {
    Rule { id: rule, network, written: at("2026-11-30T00:00:00Z"), spec }
}

#[test]
fn a_quiet_post_is_nudged_once_after_its_days_and_never_once_answered() {
    let quiet = spec(Trigger::Quiet { days: 3 }, vec![Condition::Author(Actor::Me)], vec![RuleAction::AskAgent { agent: None }]);
    let (rule, network) = (id("rule"), net());
    let rule = rule_of(&rule, &network, &quiet);
    let mut post = facts(ActorKind::Me, "Is time real?");
    let mut log = RunLog::default();
    assert!(!rule.waits_out(&id("p"), &post, &log, at("2026-12-03T12:00:00Z")), "two days only");
    assert!(rule.waits_out(&id("p"), &post, &log, at("2026-12-04T10:00:00Z")));
    log.push(run("rule", Some("p"), "2026-12-04T10:00:00Z"));
    assert!(!rule.waits_out(&id("p"), &post, &log, at("2026-12-05T10:00:00Z")), "once per post");
    post.replies = 1;
    assert!(!rule.waits_out(&id("q"), &post, &RunLog::default(), at("2026-12-05T10:00:00Z")), "it has a reply");
}

#[test]
fn a_rule_on_every_post_only_waits_on_posts_written_after_it_but_a_watched_one_counts() {
    let aged = spec(Trigger::Aged { days: 7 }, vec![], vec![RuleAction::Archive]);
    let (rule, network) = (id("rule"), net());
    let mut old = facts(ActorKind::Me, "old #temp");
    old.written = at("2026-10-01T00:00:00Z");
    assert!(!rule_of(&rule, &network, &aged).waits_out(&id("p"), &old, &RunLog::default(), at("2026-12-05T00:00:00Z")));
    let watched = RuleSpec { scope: RuleScope::Watch(id("p")), ..aged };
    assert!(rule_of(&rule, &network, &watched).waits_out(&id("p"), &old, &RunLog::default(), at("2026-12-05T00:00:00Z")));
}

#[test]
fn a_moment_runs_once_and_a_repeat_runs_once_per_round_even_after_a_long_sleep() {
    let tz = TimeZone::UTC;
    let monday = at("2026-12-07T09:00:00Z");
    let once = spec(Trigger::At { moment: monday, repeat: None }, vec![], vec![]);
    let (rule, network) = (id("rule"), net());
    let mut log = RunLog::default();
    assert!(!rule_of(&rule, &network, &once).moment_due(&log, at("2026-12-07T08:59:00Z"), &tz));
    assert!(rule_of(&rule, &network, &once).moment_due(&log, monday, &tz));
    log.push(run("rule", None, "2026-12-07T09:00:00Z"));
    assert!(!rule_of(&rule, &network, &once).moment_due(&log, at("2027-01-01T00:00:00Z"), &tz));

    let weekly = spec(Trigger::At { moment: monday, repeat: Some(Repeat::Weekly) }, vec![], vec![]);
    assert!(!rule_of(&rule, &network, &weekly).moment_due(&log, at("2026-12-10T00:00:00Z"), &tz));
    let woke = at("2027-01-06T12:00:00Z");
    assert!(rule_of(&rule, &network, &weekly).moment_due(&log, woke, &tz), "slept through four rounds: runs once");
    log.push(run("rule", None, "2027-01-06T12:00:00Z"));
    assert!(!rule_of(&rule, &network, &weekly).moment_due(&log, at("2027-01-08T00:00:00Z"), &tz));
    assert_eq!(next_round(monday, Repeat::Weekly, woke, &tz), at("2027-01-11T09:00:00Z"));
}

#[test]
fn monthly_rounds_keep_the_day_of_the_month() {
    let tz = TimeZone::UTC;
    let first = at("2026-12-15T08:00:00Z");
    assert_eq!(next_round(first, Repeat::Monthly, first, &tz), at("2027-01-15T08:00:00Z"));
    assert_eq!(next_round(first, Repeat::Daily, at("2026-12-20T09:00:00Z"), &tz), at("2026-12-21T08:00:00Z"));
}
