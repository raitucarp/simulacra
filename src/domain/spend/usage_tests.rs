//! The usage ledger (what was spent, by day and source) and the pace of agents' own posts.

use super::*;
use crate::domain::ProfileId;
use jiff::{SignedDuration, Timestamp};

fn agent(id: &str) -> UsageSource {
    UsageSource::Agent(ProfileId::new(id))
}

#[test]
fn a_source_keeps_its_key_and_an_unknown_key_counts_as_the_tools() {
    for source in [agent("ada"), UsageSource::Tools, UsageSource::Search, UsageSource::Earlier] {
        assert_eq!(UsageSource::from_key(&source.key()), source);
    }
    assert_eq!(UsageSource::from_key("something-new"), UsageSource::Tools);
}

#[test]
fn the_ledger_adds_up_today_this_month_and_each_source() {
    let mut ledger = UsageLedger::default();
    ledger.record("2026-12-11", agent("ada"), 2, 900);
    ledger.record("2026-12-11", agent("ada"), 1, 300);
    ledger.record("2026-12-11", UsageSource::Tools, 1, 100);
    ledger.record("2026-12-02", agent("bo"), 4, 2_000);
    ledger.record("2026-11-30", agent("bo"), 9, 9_000);
    assert_eq!(ledger.rows().len(), 4, "one row per day and source");
    assert_eq!(ledger.on("2026-12-11"), UsageTotal { requests: 4, tokens: 1_300 });
    assert_eq!(ledger.month("2026-12-11"), UsageTotal { requests: 8, tokens: 3_300 });
    let sources = ledger.by_source("2026-12-11");
    assert_eq!(sources.iter().map(|s| s.source.clone()).collect::<Vec<_>>(), [agent("bo"), agent("ada"), UsageSource::Tools]);
    assert_eq!(sources[0].today, UsageTotal::default(), "bo spent nothing today");
    assert_eq!(sources[1].today, UsageTotal { requests: 3, tokens: 1_200 });
    assert_eq!(month_of("2026-12-11"), "2026-12");
}

fn at(minutes: i64) -> Timestamp {
    "2026-12-11T10:00:00Z".parse::<Timestamp>().expect("time") + SignedDuration::from_mins(minutes)
}

#[test]
fn the_pace_allows_so_many_starts_an_hour_and_opens_as_they_age() {
    let mut pace = PostPace::default();
    assert!(pace.has_room(at(0), 2));
    pace.started(at(0));
    pace.started(at(10));
    assert!(!pace.has_room(at(20), 2), "two starts in the hour fill a limit of two");
    assert_eq!(pace.next_room(at(20), 2), Some(at(60)));
    assert!(pace.has_room(at(61), 2), "the first start has left the hour");
    assert_eq!(pace.next_room(at(61), 2), None);
}
