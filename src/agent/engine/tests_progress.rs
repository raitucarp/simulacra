//! Progress replies (D12): the delegated item in the prompt, and nothing posted without a model.

use super::kind::JobKind;
use super::*;
use crate::agent::runtime::EnginePlan;
use crate::agent::{LlmClient, LlmSettings};
use crate::domain::{AuthoredPost, NetworkId, Post, Profile};

fn agent() -> Profile {
    Profile::new_agent("agent_ada", "Ada", "@ada", "Analyst")
}

fn parent() -> AuthoredPost {
    let post = Post::create("post_launch", "net_work", "user_main", "Launch\n[ ] write the notes @ada").unwrap();
    AuthoredPost::new(post, Profile::new_primary("user_main", "Sam", "@sam"))
}

fn kind() -> JobKind {
    JobKind::Progress { parent: parent(), item: "write the notes".into() }
}

#[test]
fn the_prompt_names_the_delegated_item_on_top_of_the_reply_prompt() {
    let prompt = kind().user_prompt(&agent());
    assert!(prompt.contains(&DialecticEngine::persona_user_prompt(&parent(), &agent())));
    assert!(prompt.contains("DELEGATED TO-DO") && prompt.contains("\"write the notes\"") && prompt.contains("Sam handed you"));
}

#[test]
fn without_a_model_no_progress_update_is_made_up() {
    let job = EngineJob { kind: kind(), agent: agent(), network: NetworkId::new("net_work"), context: PromptContext::default(), plan: EnginePlan::from_client(LlmClient::new(LlmSettings::default())), tools: None, roll: 0 };
    let outcome = DialecticEngine::run_engine_job(job);
    assert!(outcome.llm_error.is_some());
    assert_eq!(outcome.reply.reply_to_id.as_ref().map(|id| id.as_str()), Some("post_launch"));
    assert_eq!(outcome.reply.author_id.as_str(), "agent_ada");
    assert!(outcome.reply.content.is_empty(), "{}", outcome.reply.content);
}

#[test]
fn a_written_progress_reply_records_what_was_asked_and_the_model() {
    use crate::agent::mock_server::{MockReply, MockServer};
    use crate::domain::post::{AiAsk, ModelRef};
    let reply = MockReply::json(serde_json::json!({ "choices": [{ "message": { "role": "assistant", "content": "The notes are half written." } }] }));
    let server = MockServer::start(vec![reply]);
    let settings = LlmSettings { provider: crate::agent::LlmProvider::OpenAi, api_key: "test-key-not-real".into(), model: "mock-model".into(), ..LlmSettings::default() };
    let plan = EnginePlan::from_client(LlmClient::new(settings).with_endpoint(&server.url));
    let job = EngineJob { kind: kind(), agent: agent(), network: NetworkId::new("net_work"), context: PromptContext::default(), plan, tools: None, roll: 0 };
    let outcome = DialecticEngine::run_engine_job(job);
    assert!(outcome.llm_error.is_none(), "{:?}", outcome.llm_error);
    let made = outcome.reply.extras.made.expect("U-17: the run is recorded");
    assert_eq!(made.asked, AiAsk::Progress { item: "write the notes".into() });
    assert_eq!(made.model, Some(ModelRef::new(crate::agent::LlmProvider::OpenAi.to_string(), "mock-model")));
}
