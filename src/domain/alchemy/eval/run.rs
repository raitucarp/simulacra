//! The run itself: every node in dependency order, from the cache when its key is unchanged.

use super::super::graph::{topological, AlchemySpec, Node, NodeId};
use std::collections::BTreeMap;
use super::super::hash::hex;
use super::super::library::Library;
use super::super::nodes;
use super::super::value::Value;
use super::inputs::{bypass, gather, key};
use super::{AiRequest, Evaluation, Evaluator, NodeState, Problem};

impl Evaluator {
    /// Runs `spec` over `library`: every node's state, and what its outputs would write.
    pub fn evaluate(&mut self, spec: &AlchemySpec, library: &dyn Library) -> Evaluation {
        let mut evaluation = Evaluation::default();
        let order = match topological(spec) {
            Ok(order) => order,
            Err(caught) => {
                for id in &caught {
                    evaluation.states.insert(*id, NodeState::Failed(Problem::Loop));
                }
                spec.nodes.iter().map(|node| node.id).filter(|id| !caught.contains(id)).collect()
            }
        };
        for id in order {
            let Some(node) = spec.node(id) else { continue };
            let state = self.state_of(spec, node, &mut evaluation, library);
            evaluation.states.insert(id, state);
        }
        self.cache.retain(|id, _| spec.node(*id).is_some());
        evaluation.writings = super::output::writings(spec, &evaluation, library);
        evaluation
    }

    fn state_of(&mut self, spec: &AlchemySpec, node: &Node, evaluation: &mut Evaluation, library: &dyn Library) -> NodeState {
        if node.muted {
            return NodeState::Muted;
        }
        let Some(inputs) = gather(spec, node, &evaluation.states, library) else {
            return NodeState::Blocked;
        };
        if node.bypassed {
            return NodeState::Ready(bypass(node, &inputs, library));
        }
        let key = key(node, &inputs);
        if node.kind.is_source() {
            return self.computed(node, key, &inputs, library);
        }
        if let Some((cached, values)) = self.cache.get(&node.id) {
            if *cached == key {
                return NodeState::Ready(values.clone());
            }
        }
        match nodes::ai_task(node, &inputs) {
            Some(ask) => answered(spec, node, key, ask, &mut evaluation.answered),
            None => self.computed(node, key, &inputs, library),
        }
    }

    fn computed(&mut self, node: &Node, key: u64, inputs: &[Value], library: &dyn Library) -> NodeState {
        self.runs += 1;
        match nodes::run(node, inputs, library) {
            Ok(values) => {
                self.cache.insert(node.id, (key, values.clone()));
                NodeState::Ready(values)
            }
            Err(problem) => NodeState::Failed(problem),
        }
    }
}

/// An agent's node: its cached answer (its request kept in `asked`, so it can be asked
/// again), or a request still waiting for one.
fn answered(spec: &AlchemySpec, node: &Node, key: u64, (input, other, task): (String, String, Option<super::AiTask>), asked: &mut BTreeMap<NodeId, AiRequest>) -> NodeState {
    let mut request = AiRequest::of(node, hex(key), input, other);
    if let Some(task) = task {
        request.task = task;
    }
    let Some(answer) = spec.answers.get(&request.key) else { return NodeState::Waiting(request) };
    asked.insert(node.id, request);
    NodeState::Ready(vec![Value::Text(answer.clone())])
}
