//! [`run_stack`]: a stack applied to a text, stage by stage. A deterministic stage answers at
//! once; an AI stage reads its answer from the cache (by [`input_hash`]) or waits for one,
//! passing its input on unchanged meanwhile.

use super::hash::input_hash;
use super::registry::get;
use super::stack::Modifier;
use super::{OpError, Text};

/// How one stage went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageStatus {
    Done,
    /// Switched off: its input passes through.
    Disabled,
    /// An operator this version does not know.
    Unknown,
    /// An AI stage with no answer for this input yet: run `prompt`, cache the answer as `hash`.
    Waiting { hash: String, prompt: String },
    Failed(OpError),
}

/// One stage: the modifier's text before and after.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stage {
    pub id: u32,
    pub input: String,
    pub output: String,
    pub status: StageStatus,
}

/// Every stage, and the text the stack ends with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackRun {
    pub stages: Vec<Stage>,
    pub output: String,
}

impl StackRun {
    /// The AI stages still waiting for an answer.
    pub fn waiting(&self) -> impl Iterator<Item = &Stage> {
        self.stages.iter().filter(|stage| matches!(stage.status, StageStatus::Waiting { .. }))
    }
}

/// One modifier on `input`.
fn stage(modifier: &Modifier, input: String, cached: &dyn Fn(&str) -> Option<String>) -> Stage {
    let (output, status) = match get(&modifier.op) {
        _ if !modifier.enabled => (input.clone(), StageStatus::Disabled),
        None => (input.clone(), StageStatus::Unknown),
        Some(op) if op.is_ai() => {
            let hash = input_hash(op.key(), &modifier.params, &input);
            match cached(&hash) {
                Some(answer) => (answer, StageStatus::Done),
                None => {
                    let prompt = op.prompt(&Text::new(input.clone()), &modifier.params).unwrap_or_default();
                    (input.clone(), StageStatus::Waiting { hash, prompt })
                }
            }
        }
        Some(op) => match op.apply(&Text::new(input.clone()), &modifier.params) {
            Ok(text) => (text.into_string(), StageStatus::Done),
            Err(err) => (input.clone(), StageStatus::Failed(err)),
        },
    };
    Stage { id: modifier.id, input, output, status }
}

/// `modifiers` applied to `text` in order; `cached` answers an AI stage by its hash.
pub fn run_stack(modifiers: &[Modifier], text: &str, cached: &dyn Fn(&str) -> Option<String>) -> StackRun {
    let mut current = text.to_string();
    let mut stages = Vec::with_capacity(modifiers.len());
    for modifier in modifiers {
        let done = stage(modifier, current, cached);
        current = done.output.clone();
        stages.push(done);
    }
    StackRun { stages, output: current }
}
