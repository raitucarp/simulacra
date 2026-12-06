//! [`TextOp`]: the operator interface every studio tool (and every node wrapping one) shares.

use super::family::Family;
use super::params::{ParamSpec, Params};
use super::text::Text;
use std::fmt;

/// Why an operator gave no text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpError {
    /// An AI operator: its [`TextOp::prompt`] must be run by an agent.
    NeedsAgent,
    /// Nothing would be left of the text.
    Empty,
}

impl fmt::Display for OpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NeedsAgent => "needs an agent",
            Self::Empty => "nothing left",
        })
    }
}

impl std::error::Error for OpError {}

pub type OpResult<T> = Result<T, OpError>;

/// One text operator. Object-safe, so a registry (or a node graph) holds `&dyn TextOp`.
pub trait TextOp: Sync + Send {
    /// Stable key: persisted in stacks, part of locale keys (`studio.op.<key>.name`) and ids.
    fn key(&self) -> &'static str;

    /// The family it is listed under.
    fn family(&self) -> Family;

    /// Icon key (a Lucide name such as `scissors`), mapped to an icon by the UI.
    fn icon(&self) -> &'static str;

    /// Art key of its illustration (`studio/<family>`): the family's picture by default.
    fn art(&self) -> &'static str {
        self.family().art()
    }

    /// Its typed parameters, with defaults and ranges.
    fn params(&self) -> &'static [ParamSpec] {
        &[]
    }

    /// Whether an agent writes the result (the shell runs [`TextOp::prompt`]).
    fn is_ai(&self) -> bool {
        false
    }

    /// The text reshaped. AI operators answer [`OpError::NeedsAgent`].
    fn apply(&self, text: &Text, params: &Params) -> OpResult<Text>;

    /// The instruction an agent follows (AI operators only).
    fn prompt(&self, _text: &Text, _params: &Params) -> Option<String> {
        None
    }

    /// `params` completed with this operator's defaults.
    fn defaults(&self) -> Params {
        Params::defaults(self.params())
    }
}
