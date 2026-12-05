//! Ready-made rules to start from. Each has a picture (`rules/<key>`) and a name in every
//! language (`rules.recipe.<key>`); the words it fills in (a tag, a collection, a series)
//! can be changed before it is saved.

use super::spec::{Actor, Condition, KindIs, Repeat, RuleAction, RuleLimits, RuleScope, RuleSpec, Trigger};
use crate::domain::document::keyed::keyed_enum;
use crate::domain::post::garden::Maturity;
use jiff::civil::{time, Weekday};
use jiff::tz::TimeZone;
use jiff::Timestamp;

keyed_enum! {
    /// A recipe. The key names its picture and its words: never rename one.
    RecipeKey {
        AnsweredDone => "answered_done",
        DraftsShelf => "drafts_shelf",
        QuietNudge => "quiet_nudge",
        EvergreenSeries => "evergreen_series",
        AskOnQuestion => "ask_on_question",
        QuotedNotify => "quoted_notify",
        WeeklyReview => "weekly_review",
        TempArchive => "temp_archive",
    }
}

/// Next Monday at nine in `tz`, after `now`.
fn next_monday_morning(now: Timestamp, tz: &TimeZone) -> Timestamp {
    let today = now.to_zoned_datetime(tz.clone()).date();
    let monday = today.nth_weekday(1, Weekday::Monday).unwrap_or(today);
    monday.to_datetime(time(9, 0, 0, 0)).to_zoned_datetime(tz.clone()).map_or(now, |zoned| zoned.timestamp())
}

fn mine() -> Condition {
    Condition::Author(Actor::Me)
}

impl RecipeKey {
    /// What the recipe does; `words` are its texts in the user's language (the tag, the
    /// collection or series name, a prompt), read by key.
    pub fn spec(self, words: &dyn Fn(&str) -> String, now: Timestamp, tz: &TimeZone) -> RuleSpec {
        let (when, conditions, then) = match self {
            Self::AnsweredDone => (Trigger::Replied { by: Actor::AnyAgent }, vec![mine(), Condition::Kind(KindIs::Question)], vec![RuleAction::MarkAnswered]),
            Self::DraftsShelf => (Trigger::Tagged { tag: words("tag") }, vec![mine()], vec![RuleAction::File { collection: words("collection") }]),
            Self::QuietNudge => (Trigger::Quiet { days: 3 }, vec![mine()], vec![RuleAction::AskAgent { agent: None }]),
            Self::EvergreenSeries => (Trigger::GardenReached { stage: Maturity::Evergreen }, vec![], vec![RuleAction::AddToSeries { series: words("series") }]),
            Self::AskOnQuestion => (Trigger::Written, vec![mine(), Condition::Kind(KindIs::Question)], vec![RuleAction::AskAgent { agent: None }]),
            Self::QuotedNotify => (Trigger::Quoted, vec![mine()], vec![RuleAction::Notify { text: words("notice") }]),
            Self::WeeklyReview => (Trigger::At { moment: next_monday_morning(now, tz), repeat: Some(Repeat::Weekly) }, vec![], vec![RuleAction::NewPost { text: words("prompt") }]),
            Self::TempArchive => (Trigger::Aged { days: 7 }, vec![Condition::HasTag(words("tag"))], vec![RuleAction::Archive]),
        };
        RuleSpec { scope: RuleScope::Matching, when, conditions, then, enabled: true, limits: RuleLimits::default(), recipe: Some(self.key().to_string()) }
    }
}
