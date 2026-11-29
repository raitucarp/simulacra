//! What the shell hands the Journey screen: the journey as folded, the progress of every
//! active quest, the class, what a Pomodoro can be linked to, and whose sheet it is.

use crate::domain::journey::pomodoro::{PomodoroCycle, PomodoroLink};
use crate::domain::journey::quests::{open_lines, DailyQuest, LineId, QuestBook, QuestStatus};
use crate::domain::journey::state::tally_since;
use crate::domain::journey::{AwardBook, Journey, JourneyClass, JourneyState, Today};
use jiff::civil::Date;
use std::collections::HashMap;
use std::rc::Rc;

/// Something a Pomodoro can work on, offered as a chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkChoice {
    pub link: PomodoroLink,
    pub label: String,
}

/// A day's or week's quest and how far it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SmallQuest {
    pub quest: DailyQuest,
    pub progress: u32,
}

impl SmallQuest {
    pub fn is_done(&self) -> bool {
        self.progress >= self.quest.objective.count
    }
}

/// The screen's data.
#[derive(Debug, Clone, PartialEq)]
pub struct JourneyData {
    pub state: Rc<JourneyState>,
    pub awards: Rc<AwardBook>,
    pub quests: Rc<QuestBook>,
    pub cycles: Rc<Vec<PomodoroCycle>>,
    pub small_quests: Vec<SmallQuest>,
    /// The story lines told to this user.
    pub lines: Vec<LineId>,
    /// Counts reached by the objectives of each active node, in objective order.
    pub objectives: HashMap<(LineId, String), Vec<u32>>,
    pub class: JourneyClass,
    pub name: String,
    pub today: Date,
    pub link_choices: Vec<LinkChoice>,
}

impl JourneyData {
    pub fn empty(today: Date) -> Self {
        Self {
            state: Rc::default(),
            awards: Rc::default(),
            quests: Rc::default(),
            cycles: Rc::default(),
            small_quests: Vec::new(),
            lines: vec![LineId::Atlas],
            objectives: HashMap::new(),
            class: JourneyClass::default(),
            name: String::new(),
            today,
            link_choices: Vec::new(),
        }
    }

    /// The data of `journey` as seen on `today`.
    pub fn of(journey: &Journey, today: &Today, name: String, link_choices: Vec<LinkChoice>) -> Self {
        let small_quests = journey.small_quests(today).into_iter().map(|quest| SmallQuest { progress: quest.progress(&journey.events), quest }).collect();
        Self {
            state: Rc::new(journey.state.clone()),
            awards: Rc::new(journey.awards.clone()),
            quests: Rc::new(journey.quests.clone()),
            cycles: Rc::new(journey.cycles.clone()),
            small_quests,
            lines: open_lines(&journey.quests, today.class),
            objectives: objective_counts(journey),
            class: today.class,
            name,
            today: today.day,
            link_choices,
        }
    }
}

/// The counts of every active node's objectives.
fn objective_counts(journey: &Journey) -> HashMap<(LineId, String), Vec<u32>> {
    let active = journey.quests.0.iter().filter(|record| record.status == QuestStatus::Active);
    active
        .filter_map(|record| {
            let node = record.line.node(&record.node)?;
            let tally = tally_since(&journey.events, record.started_at);
            let counts = node.objectives.iter().map(|objective| objective.progress(&tally)).collect();
            Some(((record.line, record.node.clone()), counts))
        })
        .collect()
}
