//! A rule in words, in the user's language: "When a post is tagged #draft, if I wrote it,
//! file it in Drafts." The sentence is the rule post's text and the editor's preview. Each
//! part has its own phrase so the editor's chips read the same words.

use crate::domain::post::garden::Maturity;
use crate::domain::rules::{Actor, Condition, KindIs, Repeat, RuleAction, RuleScope, RuleSpec, Trigger};
use crate::domain::symbols::EntryState;
use crate::domain::ProfileId;
use crate::state::AppState;
use rust_i18n::t;

/// How an agent is named in a sentence.
pub type Names<'a> = dyn Fn(&ProfileId) -> String + 'a;

/// Agents named as `state` knows them (by id when one is gone).
pub fn names_of(state: &AppState) -> impl Fn(&ProfileId) -> String + '_ {
    |id| state.find_author(id).map_or_else(|| id.to_string(), |profile| profile.name.clone())
}

/// "3 days", "1 day".
pub fn days(count: u32) -> String {
    crate::i18n::t_count("rules.days", count as usize)
}

pub fn state_name(state: EntryState) -> String {
    let key = match state {
        EntryState::Open => "open",
        EntryState::Done => "done",
        EntryState::Migrated => "migrated",
        EntryState::Scheduled => "scheduled",
        EntryState::Dropped => "dropped",
        EntryState::Delegated => "delegated",
    };
    crate::ui::features::data::tr(&format!("symbols.state.{key}"))
}

pub fn stage_name(stage: Maturity) -> String {
    crate::ui::features::data::tr(&format!("posts.garden.stage.{}", stage.key()))
}

/// Who, in words.
pub fn actor(names: &Names, who: &Actor) -> String {
    match who {
        Actor::Me => t!("rules.who.me").to_string(),
        Actor::AnyAgent => t!("rules.who.any_agent").to_string(),
        Actor::Anyone => t!("rules.who.anyone").to_string(),
        Actor::Agent(id) => names(id),
    }
}

/// When, in words: "a post is quoted", "this post gets no reply for 3 days".
pub fn trigger(names: &Names, scope: &RuleScope, when: &Trigger) -> String {
    let post = match scope {
        RuleScope::Watch(_) => t!("rules.post.this").to_string(),
        RuleScope::Matching => t!("rules.post.any").to_string(),
    };
    let p = post.as_str();
    match when {
        Trigger::Written => t!("rules.when.written", post = p).to_string(),
        Trigger::Replied { by } => t!("rules.when.replied", post = p, who = actor(names, by)).to_string(),
        Trigger::Quoted => t!("rules.when.quoted", post = p).to_string(),
        Trigger::Linked => t!("rules.when.linked", post = p).to_string(),
        Trigger::Answered => t!("rules.when.answered", post = p).to_string(),
        Trigger::Tagged { tag } => t!("rules.when.tagged", post = p, tag = crate::domain::rules::plain_tag(tag)).to_string(),
        Trigger::StateChanged { to } => t!("rules.when.state", post = p, state = state_name(*to)).to_string(),
        Trigger::GardenReached { stage } => t!("rules.when.garden", post = p, stage = stage_name(*stage)).to_string(),
        Trigger::Filed { collection } => t!("rules.when.filed", post = p, collection = collection).to_string(),
        Trigger::Liked => t!("rules.when.liked", post = p).to_string(),
        Trigger::Edited => t!("rules.when.edited", post = p).to_string(),
        Trigger::Quiet { days: n } => t!("rules.when.quiet", post = p, days = days(*n)).to_string(),
        Trigger::Aged { days: n } => t!("rules.when.aged", post = p, days = days(*n)).to_string(),
        Trigger::At { moment, repeat } => moment_words(*moment, *repeat),
    }
}

/// A day of the week, in words.
fn weekday(day: jiff::civil::Weekday) -> String {
    crate::ui::features::data::tr(&format!("traits.weekday.{}", format!("{day:?}").to_lowercase()))
}

fn moment_words(moment: jiff::Timestamp, repeat: Option<Repeat>) -> String {
    let at = crate::time::local(moment);
    let (time, date) = (format!("{:02}:{:02}", at.hour(), at.minute()), at.date().to_string());
    match repeat {
        None => t!("rules.when.at", date = date, time = time).to_string(),
        Some(Repeat::Daily) => t!("rules.when.daily", time = time).to_string(),
        Some(Repeat::Weekly) => t!("rules.when.weekly", day = weekday(at.date().weekday()), time = time).to_string(),
        Some(Repeat::Monthly) => t!("rules.when.monthly", day = at.day(), time = time).to_string(),
    }
}

/// A condition, in words: "I wrote it", "it has #draft".
pub fn condition(names: &Names, condition: &Condition) -> String {
    match condition {
        Condition::Author(who) => t!("rules.if.author", who = actor(names, who)).to_string(),
        Condition::HasTag(tag) => t!("rules.if.tag", tag = crate::domain::rules::plain_tag(tag)).to_string(),
        Condition::Contains(words) => t!("rules.if.contains", words = words.trim()).to_string(),
        Condition::Kind(KindIs::Question) => t!("rules.if.question").to_string(),
        Condition::Kind(KindIs::Todo) => t!("rules.if.todo").to_string(),
        Condition::Kind(KindIs::Feeling) => t!("rules.if.feeling").to_string(),
        Condition::InCollection(name) => t!("rules.if.collection", collection = name).to_string(),
        Condition::State(s) => t!("rules.if.state", state = state_name(*s)).to_string(),
        Condition::Garden(stage) => t!("rules.if.garden", stage = stage_name(*stage)).to_string(),
        Condition::OlderThan(n) => t!("rules.if.older", days = days(*n)).to_string(),
        Condition::NewerThan(n) => t!("rules.if.newer", days = days(*n)).to_string(),
    }
}

/// An action, in words: "file it in Drafts", "ask an agent to reply".
pub fn action(names: &Names, action: &RuleAction) -> String {
    match action {
        RuleAction::AskAgent { agent: None } => t!("rules.then.ask_any").to_string(),
        RuleAction::AskAgent { agent: Some(id) } => t!("rules.then.ask", agent = names(id)).to_string(),
        RuleAction::Reply { text } => t!("rules.then.reply", text = text.trim()).to_string(),
        RuleAction::NewPost { text } => t!("rules.then.new_post", text = text.trim()).to_string(),
        RuleAction::AddTag { tag } => t!("rules.then.tag", tag = crate::domain::rules::plain_tag(tag)).to_string(),
        RuleAction::File { collection } => t!("rules.then.file", collection = collection).to_string(),
        RuleAction::SetState { state: s } => t!("rules.then.state", state = state_name(*s)).to_string(),
        RuleAction::MarkAnswered => t!("rules.then.answered").to_string(),
        RuleAction::SetGarden { stage } => t!("rules.then.garden", stage = stage_name(*stage)).to_string(),
        RuleAction::AddToSeries { series } => t!("rules.then.series", series = series).to_string(),
        RuleAction::Archive => t!("rules.then.archive").to_string(),
        RuleAction::Notify { text } => t!("rules.then.notify", text = text.trim()).to_string(),
        RuleAction::SetReminder { days: n } => t!("rules.then.remind", days = days(*n)).to_string(),
    }
}

/// The whole rule as one sentence.
pub fn sentence(names: &Names, spec: &RuleSpec) -> String {
    let when = trigger(names, &spec.scope, &spec.when);
    let then = spec.then.iter().map(|a| action(names, a)).collect::<Vec<_>>().join(&t!("rules.then_join"));
    if spec.conditions.is_empty() {
        return t!("rules.sentence", when = when, then = then).to_string();
    }
    let conditions = spec.conditions.iter().map(|c| condition(names, c)).collect::<Vec<_>>().join(&t!("rules.and"));
    t!("rules.sentence_if", when = when, conditions = conditions, then = then).to_string()
}
