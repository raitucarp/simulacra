//! What each node does, family by family. Every function here is pure: inputs and settings
//! in, values out, the same every time (chance nodes draw from their seed).

pub mod analysis;
pub mod chance;
pub mod coagulate;
pub mod dissolve;
pub mod rng;
pub mod sentiment;
mod source;
pub mod theory;

use super::eval::{AiTask, Problem};
use super::family::Family;
use super::graph::Node;
use super::kind::NodeKind;
use super::library::Library;
use super::value::Value;
use crate::domain::PostId;

/// A node's inputs and settings, as its family reads them.
pub(crate) struct Args<'a> {
    pub node: &'a Node,
    pub inputs: &'a [Value],
    pub library: &'a dyn Library,
}

impl Args<'_> {
    pub fn text(&self, index: usize) -> String {
        match self.inputs.get(index) {
            Some(Value::Text(text)) => text.clone(),
            Some(other) => other.preview(),
            None => String::new(),
        }
    }

    pub fn fragments(&self, index: usize) -> Vec<String> {
        match self.inputs.get(index) {
            Some(Value::Fragments(parts)) => parts.clone(),
            _ => Vec::new(),
        }
    }

    pub fn posts(&self, index: usize) -> Vec<PostId> {
        match self.inputs.get(index) {
            Some(Value::Posts(ids)) => ids.clone(),
            _ => Vec::new(),
        }
    }

    /// The seed on input `index`, or the node's own seed setting when nothing seeds it.
    pub fn seed(&self, index: usize) -> u64 {
        match self.inputs.get(index) {
            Some(Value::Seed(seed)) if *seed != 0 => *seed,
            _ => self.node.number("seed").abs() as u64,
        }
    }
}

/// Runs a deterministic node.
pub(crate) fn run(node: &Node, inputs: &[Value], library: &dyn Library) -> Result<Vec<Value>, Problem> {
    let args = Args { node, inputs, library };
    match node.kind.family() {
        Family::Sources => source::run(&args),
        Family::Dissolve => Ok(vec![Value::Fragments(dissolve::run(&args))]),
        Family::Coagulate => Ok(vec![coagulate::run(&args)]),
        Family::Chance => Ok(vec![chance::run(&args)]),
        Family::Analysis => Ok(analysis::run(&args)),
        Family::Theory => Ok(theory::run(&args)),
        Family::Transmute => super::transmute::apply(&args),
        Family::Ai => Ok(vec![Value::Text(args.text(0))]),
        Family::Output => Ok(vec![inputs.first().cloned().unwrap_or(Value::Text(String::new()))]),
    }
}

/// What an agent would be asked by `node` (its text, a second text, and the task when it
/// is not the node kind's own), or `None` for a node that runs at once.
pub(crate) fn ai_task(node: &Node, inputs: &[Value]) -> Option<(String, String, Option<AiTask>)> {
    let first = |index: usize| inputs.get(index).map(Value::preview).unwrap_or_default();
    if node.kind.is_ai() {
        return Some((first(0), first(1), None));
    }
    if node.kind == NodeKind::Transmute {
        return super::transmute::ai_task(node, &first(0)).map(|task| (first(0), String::new(), Some(task)));
    }
    None
}
