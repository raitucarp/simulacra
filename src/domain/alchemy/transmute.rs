//! Transmute: the adapter between the bench and the text-operator library (rhetoric, Oulipo,
//! register, point of view, cut-up and the rest). Each registered operator becomes one entry
//! of the Add menu's Transmute family, a `transmute` node naming the operator's key. The bench
//! writes no operators of its own: until the library registers some, the family is empty.

use super::eval::{AiTask, Problem};
use super::graph::Node;
use super::params::{ParamDef, ParamValue};
use super::value::Value;
use super::nodes::Args;
use std::collections::BTreeMap;

/// A text operator as the bench sees it: the library's operator, adapted.
pub trait TransmuteOp: Send + Sync {
    /// Stable key, stored in a node's `operator` setting.
    fn key(&self) -> &'static str;
    /// The group the Add menu files it under (`rhetoric`, `oulipo`, …).
    fn group(&self) -> &'static str;
    /// Its icon's key in the icon registry.
    fn icon(&self) -> &'static str;
    /// Its illustration's art key.
    fn art(&self) -> &'static str;
    /// Its own settings (stored on the node beside `operator`).
    fn params(&self) -> &'static [ParamDef];
    /// Whether an agent does the work (through the generation queue).
    fn is_ai(&self) -> bool;
    /// The transformed text (deterministic operators).
    fn apply(&self, text: &str, params: &BTreeMap<String, ParamValue>) -> String;
    /// What an agent is told to do (AI operators).
    fn instruction(&self, params: &BTreeMap<String, ParamValue>) -> String;
}

/// The registered operators. The text-operator library's registry is adapted in here.
static REGISTRY: &[&dyn TransmuteOp] = &[];

/// Every registered operator, in the library's order.
pub fn operators() -> &'static [&'static dyn TransmuteOp] {
    REGISTRY
}

/// The operator with key `key`.
pub fn operator(key: &str) -> Option<&'static dyn TransmuteOp> {
    operators().iter().copied().find(|op| op.key() == key)
}

/// Runs a deterministic operator over the node's text.
pub(crate) fn apply(args: &Args) -> Result<Vec<Value>, Problem> {
    let op = operator(&args.node.text("operator")).ok_or(Problem::UnknownOperator)?;
    Ok(vec![Value::Text(op.apply(&args.text(0), &args.node.params))])
}

/// The agent's task for an AI operator (`None` for a deterministic or unknown one).
pub(crate) fn ai_task(node: &Node, _text: &str) -> Option<AiTask> {
    let op = operator(&node.text("operator")).filter(|op| op.is_ai())?;
    Some(AiTask::Operator { key: op.key().to_string(), instruction: op.instruction(&node.params) })
}
