//! The quest book: one record per node the user has reached, as kept in `journey_quests`.

use super::{LineId, Next, QuestNode};
use crate::domain::document::keyed::keyed_enum;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

keyed_enum! {
    /// Where a reached node stands.
    QuestStatus {
        Active => "active",
        Done => "done",
    }
}

/// One node reached.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestRecord {
    pub line: LineId,
    pub node: String,
    pub status: QuestStatus,
    /// Its objectives count from here.
    pub started_at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<Timestamp>,
    /// The road taken after it, when it offered a choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choice: Option<String>,
}

impl QuestRecord {
    /// `node` of `line`, begun at `now`.
    pub fn started(line: LineId, node: &str, now: Timestamp) -> Self {
        Self { line, node: node.to_string(), status: QuestStatus::Active, started_at: now, completed_at: None, choice: None }
    }
}

/// How a node looks on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeState {
    /// Not reached (and maybe never, when another road was taken).
    Ahead,
    Active,
    /// Done and waiting for the user to pick a road.
    Choosing,
    Done,
}

/// Every record.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QuestBook(pub Vec<QuestRecord>);

impl QuestBook {
    /// The record of `node` in `line`.
    pub fn record(&self, line: LineId, node: &str) -> Option<&QuestRecord> {
        self.0.iter().find(|record| record.line == line && record.node == node)
    }

    /// How `node` of `line` looks.
    pub fn state_of(&self, line: LineId, node: &QuestNode) -> NodeState {
        match self.record(line, node.id) {
            None => NodeState::Ahead,
            Some(record) if record.status == QuestStatus::Active => NodeState::Active,
            Some(record) if matches!(node.next, Next::Choice(_)) && record.choice.is_none() => NodeState::Choosing,
            Some(_) => NodeState::Done,
        }
    }

    /// The node of `line` the user is at: active, or waiting for a choice.
    pub fn current(&self, line: LineId) -> Option<(&'static QuestNode, NodeState)> {
        line.nodes().iter().map(|node| (node, self.state_of(line, node))).find(|(_, state)| matches!(state, NodeState::Active | NodeState::Choosing))
    }

    /// Whether `line` has been begun.
    pub fn has_begun(&self, line: LineId) -> bool {
        self.0.iter().any(|record| record.line == line)
    }

    /// Whether an ending of `line` is done.
    pub fn is_finished(&self, line: LineId) -> bool {
        line.nodes().iter().any(|node| node.next == Next::End && self.state_of(line, node) == NodeState::Done)
    }

    /// Choices made in every line.
    pub fn choices_made(&self) -> u32 {
        self.0.iter().filter(|record| record.choice.is_some()).count() as u32
    }

    /// Done nodes, newest first (the quest log).
    pub fn log(&self) -> Vec<&QuestRecord> {
        let mut done: Vec<&QuestRecord> = self.0.iter().filter(|record| record.status == QuestStatus::Done).collect();
        done.sort_by_key(|record| std::cmp::Reverse(record.completed_at));
        done
    }

    /// The book with `record` added or replaced.
    pub fn with(mut self, record: QuestRecord) -> Self {
        self.0.retain(|old| (old.line, &old.node) != (record.line, &record.node));
        self.0.push(record);
        self
    }
}
