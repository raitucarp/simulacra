//! Transmute: the adapter between the bench and the Text studio's operators
//! ([`crate::domain::text_ops`]). Each registered operator is one entry of the Add menu's
//! Transmute family, filed under its studio family: a `transmute` node naming the operator's
//! key. The bench writes no operators of its own.

use super::eval::{AiTask, Problem};
use super::graph::Node;
use super::nodes::Args;
use super::params::ParamValue as NodeValue;
use super::value::Value;
use crate::domain::text_ops::{self, OpError, ParamKind, ParamValue, Params, Text, TextOp};

/// Every operator, in the Text studio's menu order.
pub fn operators() -> &'static [&'static dyn TextOp] {
    text_ops::registry()
}

/// The operator with key `key`.
pub fn operator(key: &str) -> Option<&'static dyn TextOp> {
    text_ops::get(key)
}

/// The operator's settings: its defaults, overridden by any the node sets under the same keys.
fn params_of(op: &dyn TextOp, node: &Node) -> Params {
    let mut params = op.defaults();
    for spec in op.params() {
        let value = match (spec.kind, node.params.get(spec.key)) {
            (ParamKind::Int { .. }, Some(NodeValue::Number(number))) => ParamValue::Int(number.round() as i64),
            (_, Some(NodeValue::Text(text))) => ParamValue::Text(text.clone()),
            _ => continue,
        };
        params.set(spec.key, value);
    }
    params
}

/// Runs a deterministic operator over the node's text (an operator that leaves nothing gives
/// empty text).
pub(crate) fn apply(args: &Args) -> Result<Vec<Value>, Problem> {
    let op = operator(&args.node.text("operator")).ok_or(Problem::UnknownOperator)?;
    let text = match op.apply(&Text::new(args.text(0)), &params_of(op, args.node)) {
        Ok(text) => text.into_string(),
        Err(OpError::Empty) => String::new(),
        Err(OpError::NeedsAgent) => args.text(0), // an AI operator is asked through `ai_task`, never applied
    };
    Ok(vec![Value::Text(text)])
}

/// The agent's task for an AI operator over `text` (`None` for a deterministic or unknown one):
/// the operator's own prompt, which already quotes the text as data.
pub(crate) fn ai_task(node: &Node, text: &str) -> Option<AiTask> {
    let op = operator(&node.text("operator")).filter(|op| op.is_ai())?;
    let prompt = op.prompt(&Text::new(text), &params_of(op, node))?;
    Some(AiTask::Operator { key: op.key().to_string(), prompt })
}
