//! Running a graph. Nodes run in dependency order; each node's result is cached under the
//! hash of its kind, settings and inputs, so a change reruns only what lies downstream of it.
//! Deterministic nodes run at once. An agent's node is answered from the graph's cache of
//! answers, or waits for a run through the generation queue ([`AiRequest`]).

mod ai;
mod inputs;
mod output;
mod run;

pub use ai::{AiRequest, AiTask};
pub use output::{ai_upstream, OutputAction, Writing};

use super::graph::NodeId;
use super::value::Value;
use crate::domain::document::keyed::keyed_enum;
use std::collections::{BTreeMap, HashMap};

keyed_enum! {
    /// Why a node could not run. Locale keys `alchemy.problem.<key>`.
    Problem {
        /// The node is caught in a loop (only a graph edited outside the bench can hold one).
        Loop => "loop",
        /// The text operator it names is not in the library.
        UnknownOperator => "unknown_operator",
        /// A source names a post, thread or collection that is gone.
        MissingSource => "missing_source",
    }
}

/// What became of one node.
#[derive(Debug, Clone, PartialEq)]
pub enum NodeState {
    /// It ran: one value per output socket (an output node holds what it would write).
    Ready(Vec<Value>),
    /// An agent has not answered it yet.
    Waiting(AiRequest),
    /// Something upstream is waiting or failed.
    Blocked,
    /// It could not run.
    Failed(Problem),
    /// It is muted: it yields nothing.
    Muted,
}

impl NodeState {
    /// The value of output `port`, when ready.
    pub fn output(&self, port: usize) -> Option<&Value> {
        match self {
            Self::Ready(values) => values.get(port),
            _ => None,
        }
    }
}

/// The result of running a graph.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Evaluation {
    pub states: BTreeMap<NodeId, NodeState>,
    /// What the output nodes would write, in graph order.
    pub writings: Vec<Writing>,
    /// The requests behind the agents' answers in the cache, by node (U-14: Redo asks again).
    pub answered: BTreeMap<NodeId, AiRequest>,
}

impl Evaluation {
    /// The agents' requests still waiting for an answer.
    pub fn pending(&self) -> Vec<&AiRequest> {
        self.states.values().filter_map(|state| match state {
            NodeState::Waiting(request) => Some(request),
            _ => None,
        }).collect()
    }

    /// The state of node `id`.
    pub fn state(&self, id: NodeId) -> Option<&NodeState> {
        self.states.get(&id)
    }

    /// A short preview of node `id`'s first output.
    pub fn preview(&self, id: NodeId) -> Option<String> {
        self.state(id)?.output(0).map(Value::preview)
    }
}

/// Runs graphs, keeping each node's last result keyed by the hash of its inputs.
#[derive(Debug, Default)]
pub struct Evaluator {
    cache: HashMap<NodeId, (u64, Vec<Value>)>,
    runs: usize,
}

impl Evaluator {
    /// How many times a node actually ran (cache hits do not count).
    pub fn runs(&self) -> usize {
        self.runs
    }

    /// Forgets every cached result.
    pub fn clear(&mut self) {
        self.cache.clear();
    }
}
