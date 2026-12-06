//! What an agent is asked by an AI node (or an AI text operator): the task, the text, and
//! the key its answer is cached under in the graph.

use super::super::graph::{Node, NodeId};
use super::super::kind::NodeKind;

/// The work an agent is asked to do.
#[derive(Debug, Clone, PartialEq)]
pub enum AiTask {
    Summarize,
    Continue,
    /// Answer the text in the agent's own voice.
    AnswerAs,
    /// Translate into the language with this code.
    Translate(String),
    /// Rewrite following this instruction (with an optional second text to draw on).
    Rewrite { instruction: String, other: String },
    /// A text operator's own instruction.
    Operator { key: String, instruction: String },
}

/// One node's question to an agent.
#[derive(Debug, Clone, PartialEq)]
pub struct AiRequest {
    pub node: NodeId,
    /// The hex hash its answer is cached under (`AlchemySpec::answers`).
    pub key: String,
    pub task: AiTask,
    pub input: String,
    /// The agent who must answer (`None`: any agent ready to write).
    pub agent: Option<String>,
}

impl AiRequest {
    /// The request of AI node `node` over `input` (`other` feeds a rewrite's second socket).
    pub(super) fn of(node: &Node, key: String, input: String, other: String) -> Self {
        let task = match node.kind {
            NodeKind::Continue => AiTask::Continue,
            NodeKind::AnswerAs => AiTask::AnswerAs,
            NodeKind::Translate => AiTask::Translate(node.text("language")),
            NodeKind::Rewrite => AiTask::Rewrite { instruction: node.text("instruction"), other },
            _ => AiTask::Summarize,
        };
        let agent = (node.kind == NodeKind::AnswerAs).then(|| node.text("agent")).filter(|agent| !agent.is_empty());
        Self { node: node.id, key, task, input, agent }
    }

    /// The instruction line put to the agent before the text.
    pub fn instruction(&self) -> String {
        match &self.task {
            AiTask::Summarize => "Summarize the text below in one or two sentences. Reply with the summary only.".to_string(),
            AiTask::Continue => "Continue the text below in the same voice for a few sentences. Reply with the continuation only.".to_string(),
            AiTask::AnswerAs => "Answer the text below in your own voice, briefly.".to_string(),
            AiTask::Translate(language) => format!("Translate the text below into the language with code '{language}'. Reply with the translation only."),
            AiTask::Rewrite { instruction, other } if other.trim().is_empty() => format!("Rewrite the text below. {instruction} Reply with the rewritten text only."),
            AiTask::Rewrite { instruction, other } => format!("Rewrite the text below, drawing on this other text: \"{other}\". {instruction} Reply with the rewritten text only."),
            AiTask::Operator { instruction, .. } => format!("{instruction} Reply with the result only."),
        }
    }

    /// The whole prompt: the instruction, then the text.
    pub fn prompt(&self) -> String {
        format!("{}\n\n\"\"\"\n{}\n\"\"\"", self.instruction(), self.input)
    }

    /// The answer used when no model can be reached: the text's opening, plainly kept.
    pub fn offline_answer(&self) -> String {
        let opening: Vec<String> = super::super::text::sentences(&self.input).into_iter().take(2).collect();
        opening.join(" ")
    }
}
