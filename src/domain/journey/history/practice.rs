//! Events of practice: journal entries, focus sessions, Pomodoros, review sessions, cards
//! recalled on a later day for the first time, and the tasks of learning goals.

use super::{Gatherer, Sources};
use crate::domain::journal::activity::SESSION_GAP_MINUTES;
use crate::domain::journey::event::EventKind;
use crate::domain::review::{Grade, ReviewEntry};
use jiff::civil::Date;
use jiff::Timestamp;

/// Hour an event known only by its day is placed at.
const NOON: i8 = 12;
const REACHED_PREFIX: &str = "reached:";

pub(super) fn gather(sources: &Sources<'_>, gatherer: &mut Gatherer<'_>) {
    for entry in sources.journal.entries.iter().filter(|entry| !entry.is_blank()) {
        gatherer.add_with(EventKind::Journal, entry.id.as_str(), entry.created_at, 1, Some(entry.day));
    }
    for session in sources.journal.sessions.iter().filter(|session| session.focused_minutes > 0) {
        gatherer.add_with(EventKind::Focus, session.id.as_str(), session.ended_at, session.focused_minutes, Some(session.day));
    }
    for cycle in sources.cycles {
        gatherer.add_with(EventKind::Pomodoro, cycle.id.as_str(), cycle.ended_at, cycle.minutes, Some(cycle.day));
    }
    reviews(sources.reviews, gatherer);
    goals(sources, gatherer);
}

/// Sessions (answers closer together than the gap) and first recalls of learnt cards.
fn reviews(log: &[ReviewEntry], gatherer: &mut Gatherer<'_>) {
    let mut sorted: Vec<&ReviewEntry> = log.iter().collect();
    sorted.sort_by_key(|entry| entry.reviewed_at);
    let mut previous: Option<&ReviewEntry> = None;
    for entry in sorted {
        let continues = previous.is_some_and(|last| last.day == entry.day && (entry.reviewed_at - last.reviewed_at).as_mins() <= SESSION_GAP_MINUTES);
        if !continues {
            gatherer.add_with(EventKind::Review, &entry.reviewed_at.to_string(), entry.reviewed_at, 1, Some(entry.day));
        }
        if entry.is_mature_review() && entry.grade != Grade::Again {
            gatherer.add_with(EventKind::Card, entry.item_id.as_str(), entry.reviewed_at, 1, Some(entry.day));
        }
        previous = Some(entry);
    }
}

fn goals(sources: &Sources<'_>, gatherer: &mut Gatherer<'_>) {
    for goal in sources.goals {
        for task in goal.tasks.iter().filter(|task| task.done) {
            let at = task.done_on.map_or(goal.created_at, noon);
            gatherer.add_with(EventKind::Goal, &task.id, at, 1, task.done_on);
        }
        if goal.completed {
            let now = gatherer.now;
            gatherer.add(EventKind::Goal, &format!("{REACHED_PREFIX}{}", goal.id.0), now);
        }
    }
}

fn noon(day: Date) -> Timestamp {
    crate::time::at_utc(day, NOON, 0, 0)
}
