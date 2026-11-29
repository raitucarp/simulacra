use super::{at, event, many};
use crate::domain::journey::quests::*;
use crate::domain::journey::{EventKind, JourneyClass, JourneyEvent};
use std::collections::HashSet;

const CLASS: JourneyClass = JourneyClass::Scholar;

fn start() -> QuestBook {
    advance(QuestBook::default(), &[], CLASS, at(0, 0)).0
}

#[test]
fn every_line_is_a_connected_graph_that_ends() {
    let mut ids = HashSet::new();
    for line in LineId::ALL {
        let nodes = line.nodes();
        let mut reached = HashSet::from([nodes[0].id]);
        for _ in nodes {
            let onward: Vec<&str> = nodes.iter().filter(|node| reached.contains(node.id)).flat_map(|node| node.next.targets()).collect();
            reached.extend(onward);
        }
        for node in nodes {
            assert!(ids.insert(node.id), "{} twice", node.id);
            assert!(reached.contains(node.id), "{} cannot be reached", node.id);
            assert!(!node.objectives.is_empty() && node.reward > 0);
            assert!(node.next.targets().iter().all(|target| line.node(target).is_some()), "{} leads nowhere", node.id);
        }
        assert!(nodes.iter().any(|node| node.next == Next::End), "{} never ends", line.key());
        let places: HashSet<(u8, u8)> = nodes.iter().map(|node| node.place).collect();
        assert_eq!(places.len(), nodes.len(), "{} stacks two nodes", line.key());
    }
}

#[test]
fn the_main_line_branches_twice_and_has_two_endings() {
    let choices = story::ATLAS.iter().filter(|node| matches!(node.next, Next::Choice(_))).count();
    let endings = story::ATLAS.iter().filter(|node| node.next == Next::End).count();
    assert_eq!((choices, endings), (3, 2));
}

#[test]
fn the_open_lines_begin_and_begin_only_once() {
    let book = start();
    assert_eq!(book.current(LineId::Atlas).map(|(node, state)| (node.id, state)), Some(("blank_page", NodeState::Active)));
    assert!(book.has_begun(LineId::Scholar) && !book.has_begun(LineId::Sage));
    let (again, step) = advance(book.clone(), &[], CLASS, at(1, 0));
    assert!(step.is_empty());
    assert_eq!(again, book);
}

#[test]
fn a_node_counts_from_the_moment_it_began() {
    let before = [event(EventKind::Post, "old", -3)];
    let (book, step) = advance(start(), &before, CLASS, at(1, 0));
    assert!(step.is_empty(), "history does not complete a quest");
    let after = [event(EventKind::Post, "new", 1)];
    let (book, step) = advance(book, &after, CLASS, at(1, 5));
    assert_eq!(step.events, [JourneyEvent::new(EventKind::Quest, "blank_page", at(1, 5)).amount(30)]);
    assert_eq!(book.state_of(LineId::Atlas, &story::ATLAS[0]), NodeState::Done);
    assert_eq!(book.current(LineId::Atlas).map(|(node, _)| node.id), Some("first_bearing"));
    assert_eq!(book.log().len(), 1);
}

/// The book with the Atlas at its first crossroads.
fn at_the_crossroads() -> QuestBook {
    let done = |node: &str| QuestRecord { status: QuestStatus::Done, completed_at: Some(at(1, 0)), ..QuestRecord::started(LineId::Atlas, node, at(0, 0)) };
    QuestBook(vec![done("blank_page"), done("first_bearing")])
}

#[test]
fn a_choice_waits_and_picks_the_branch() {
    let book = at_the_crossroads();
    assert_eq!(book.current(LineId::Atlas).map(|(node, state)| (node.id, state)), Some(("first_bearing", NodeState::Choosing)));
    assert!(advance(book.clone(), &many(EventKind::Reply, 9, 2), JourneyClass::Sage, at(3, 0)).1.records.iter().all(|record| record.line != LineId::Atlas), "it does not walk on by itself");
    assert!(choose(book.clone(), LineId::Atlas, "first_bearing", "forest", at(3, 0)).is_none(), "that road is offered elsewhere");
    let (book, step) = choose(book, LineId::Atlas, "first_bearing", "mountain", at(3, 0)).expect("a road");
    assert_eq!(step.records.len(), 2);
    assert_eq!(book.current(LineId::Atlas).map(|(node, _)| node.id), Some("foothills"));
    assert_eq!(book.state_of(LineId::Atlas, LineId::Atlas.node("river_mouth").expect("a node")), NodeState::Ahead);
    assert!(choose(book.clone(), LineId::Atlas, "first_bearing", "river", at(4, 0)).is_none(), "a road once taken stays taken");
    assert_eq!(book.choices_made(), 1);
}

#[test]
fn two_branches_meet_again_and_the_line_can_be_finished() {
    let record = |node: &str, status| QuestRecord { status, completed_at: Some(at(1, 0)), ..QuestRecord::started(LineId::Atlas, node, at(0, 0)) };
    let book = QuestBook(vec![record("open_atlas", QuestStatus::Active)]);
    assert!(!book.is_finished(LineId::Atlas));
    let mut events = many(EventKind::Post, 5, 1);
    events.push(event(EventKind::Garden, "g", 1));
    let (book, step) = advance(book, &events, CLASS, at(2, 0));
    assert!(book.is_finished(LineId::Atlas));
    assert!(step.events.iter().any(|event| event.source == "open_atlas" && event.amount == 250));
    assert!(book.current(LineId::Atlas).is_none());
    let crossing = ["delta", "summit"].map(|id| LineId::Atlas.node(id).expect("a node").next);
    assert_eq!(crossing, [Next::Then("crossing"); 2]);
}

#[test]
fn a_class_line_keeps_its_place_when_the_class_changes() {
    let book = start();
    assert_eq!(open_lines(&book, JourneyClass::Gardener), [LineId::Atlas, LineId::Scholar, LineId::Gardener]);
    let (book, _) = advance(book, &[], JourneyClass::Gardener, at(1, 0));
    assert!(book.has_begun(LineId::Gardener) && book.has_begun(LineId::Scholar));
}
