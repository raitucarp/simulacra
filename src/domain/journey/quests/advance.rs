//! The quest state machine: begins the open lines, completes active nodes whose objectives
//! are met by the events since they began, and starts what follows. A node that offers a
//! choice waits until the user picks a road. Running it again changes nothing more.

use super::book::{QuestBook, QuestRecord, QuestStatus};
use super::{LineId, Next, QuestNode};
use crate::domain::journey::event::{EventKind, JourneyEvent};
use crate::domain::journey::state::tally_since;
use crate::domain::journey::JourneyClass;
use jiff::Timestamp;

/// What one step changed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Advance {
    /// Records begun or completed, to be saved.
    pub records: Vec<QuestRecord>,
    /// The quest events earned.
    pub events: Vec<JourneyEvent>,
}

impl Advance {
    pub fn is_empty(&self) -> bool {
        self.records.is_empty() && self.events.is_empty()
    }
}

/// The lines that are told: the main one, the class's, and any class line already begun.
pub fn open_lines(book: &QuestBook, class: JourneyClass) -> Vec<LineId> {
    let own = LineId::of_class(class);
    LineId::ALL.iter().copied().filter(|line| *line == LineId::Atlas || *line == own || book.has_begun(*line)).collect()
}

/// The book after `events`, and what changed.
pub fn advance(book: QuestBook, events: &[JourneyEvent], class: JourneyClass, now: Timestamp) -> (QuestBook, Advance) {
    let mut step = Advance::default();
    let mut book = book;
    for line in open_lines(&book, class) {
        if !book.has_begun(line) {
            if let Some(first) = line.nodes().first() {
                book = begun(book, line, first.id, now, &mut step);
            }
        }
        book = advance_line(book, line, events, now, &mut step);
    }
    (book, step)
}

/// Completes the active node of `line` if it is met, and begins what plainly follows.
fn advance_line(book: QuestBook, line: LineId, events: &[JourneyEvent], now: Timestamp, step: &mut Advance) -> QuestBook {
    let met = |node: &&QuestNode| {
        book.record(line, node.id).is_some_and(|record| record.status == QuestStatus::Active && node.is_met(&tally_since(events, record.started_at)))
    };
    let Some(node) = line.nodes().iter().find(met) else { return book };
    let Some(active) = book.record(line, node.id).cloned() else { return book };
    let done = QuestRecord { status: QuestStatus::Done, completed_at: Some(now), ..active };
    step.records.push(done.clone());
    step.events.push(JourneyEvent::new(EventKind::Quest, node.id, now).amount(node.reward));
    let book = book.with(done);
    match node.next {
        Next::Then(next) => begun(book, line, next, now, step),
        Next::Choice(_) | Next::End => book,
    }
}

/// `node` begun at `now` (a node two roads lead to is begun once).
fn begun(book: QuestBook, line: LineId, node: &str, now: Timestamp, step: &mut Advance) -> QuestBook {
    if book.record(line, node).is_some() {
        return book;
    }
    let record = QuestRecord::started(line, node, now);
    step.records.push(record.clone());
    book.with(record)
}

/// Takes the road `choice` after the done node `node`; `None` when it is not offered there.
pub fn choose(book: QuestBook, line: LineId, node: &str, choice: &str, now: Timestamp) -> Option<(QuestBook, Advance)> {
    let Next::Choice(roads) = line.node(node)?.next else { return None };
    let road = roads.iter().find(|road| road.key == choice)?;
    let record = book.record(line, node).filter(|record| record.status == QuestStatus::Done && record.choice.is_none())?.clone();
    let chosen = QuestRecord { choice: Some(choice.to_string()), ..record };
    let mut step = Advance { records: vec![chosen.clone()], events: Vec::new() };
    let book = begun(book.with(chosen), line, road.leads_to, now, &mut step);
    Some((book, step))
}
