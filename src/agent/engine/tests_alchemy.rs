//! Alchemy: an agent asked by an AI node reads the node's instruction and text, and its reply
//! carries the graph's mark with the key its answer is cached under; a failed call brings no
//! made-up answer.

use super::kind::JobKind;
use super::*;
use crate::agent::runtime::EnginePlan;
use crate::agent::{LlmClient, LlmSettings};
use crate::domain::alchemy::{AiRequest, AiTask, NodeId};
use crate::domain::{AuthoredPost, NetworkId, Post, Profile};

fn agent() -> Profile {
    Profile::new_agent("agent_ada", "Ada", "@ada", "Analyst")
}

fn graph() -> AuthoredPost {
    let post = Post::create("post_graph", "net_work", "user_main", "Cut-up").unwrap();
    AuthoredPost::new(post, Profile::new_primary("user_main", "Sam", "@sam"))
}

fn kind() -> JobKind {
    let request = AiRequest { node: NodeId(4), key: "00ff00ff00ff00ff".to_string(), task: AiTask::Summarize, input: "The tide came in. The boats rose. Nobody spoke.".to_string(), agent: None };
    JobKind::Alchemy { parent: graph(), request }
}

#[test]
fn the_prompt_is_the_nodes_instruction_and_text() {
    let prompt = kind().user_prompt(&agent());
    assert!(prompt.starts_with("Summarize the text below") && prompt.contains("The boats rose."), "{prompt}");
}

#[test]
fn the_answer_carries_the_graphs_mark_and_key() {
    let job = EngineJob { kind: kind(), agent: agent(), network: NetworkId::new("net_work"), context: PromptContext::default(), plan: EnginePlan::from_client(LlmClient::new(LlmSettings::default())), tools: None, roll: 0 };
    let outcome = DialecticEngine::run_engine_job(job);
    let mark = outcome.reply.extras.alchemy.expect("a mark");
    assert_eq!((mark.graph.as_str(), mark.node, mark.key.as_str()), ("post_graph", NodeId(4), "00ff00ff00ff00ff"));
    assert!(outcome.llm_error.is_some(), "the failed call is reported");
    assert!(outcome.reply.content.trim().is_empty(), "no made-up answer stands in for the model's: {}", outcome.reply.content);
}
