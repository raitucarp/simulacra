//! Timed rules, checked on the heartbeat: a post nobody replied to, a post that reached an
//! age, a moment that came. Each waiting rule runs once per post; a moment runs once, or
//! once per round. A computer that slept through several rounds runs the rule once, and the
//! next round counts from then.

use super::evaluate::Rule;
use super::facts::{after_days, PostFacts};
use super::run::RunLog;
use super::spec::{Repeat, RuleScope, Trigger};
use crate::domain::PostId;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};

/// How many rounds are skipped at most while looking for the next one (thirty years daily).
const MAX_ROUNDS: usize = 11_000;

/// The first round of `moment` repeating every `repeat` that comes after `after`.
pub fn next_round(moment: Timestamp, repeat: Repeat, after: Timestamp, tz: &TimeZone) -> Timestamp {
    let start = moment.to_zoned_datetime(tz.clone());
    let step = match repeat {
        Repeat::Daily => 1.day(),
        Repeat::Weekly => 1.week(),
        Repeat::Monthly => 1.month(),
    };
    (1..=MAX_ROUNDS as i64)
        .filter_map(|n| start.checked_add(step.checked_mul(n).ok()?).ok())
        .map(|zoned| zoned.timestamp())
        .find(|round| *round > after)
        .unwrap_or(Timestamp::MAX)
}

impl Rule<'_> {
    /// Whether a rule waiting on a post (no reply, an age) runs for the post with `facts` at
    /// `now`. A rule on any matching post only waits on posts written after it, so a new rule
    /// never sets off a burst of runs on old posts.
    pub fn waits_out(&self, post: &PostId, facts: &PostFacts, log: &RunLog, now: Timestamp) -> bool {
        let (days, quiet) = match self.spec.when {
            Trigger::Quiet { days } => (days, true),
            Trigger::Aged { days } => (days, false),
            _ => return false,
        };
        let newer = matches!(self.spec.scope, RuleScope::Watch(_)) || facts.written >= self.written;
        newer
            && (!quiet || facts.replies == 0)
            && now >= after_days(facts.written, days)
            && !log.ran_on(self.id, post)
            && facts.meets_all(&self.spec.conditions, now)
            && self.may_run(log, now)
    }

    /// Whether a rule on a moment is due at `now`.
    pub fn moment_due(&self, log: &RunLog, now: Timestamp, tz: &TimeZone) -> bool {
        let Trigger::At { moment, repeat } = self.spec.when else { return false };
        let due = match (repeat, log.last_run(self.id)) {
            (_, None) => now >= moment,
            (None, Some(_)) => false,
            (Some(repeat), Some(last)) => now >= moment && next_round(moment, repeat, last, tz) <= now,
        };
        due && self.may_run(log, now)
    }
}
