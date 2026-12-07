//! Frames: an agent asked to fill a slot reads what the tool asks there, and its reply (even
//! offline) holds that slot.

use super::kind::JobKind;
use super::*;
use crate::agent::runtime::EnginePlan;
use crate::agent::{LlmClient, LlmSettings};
use crate::domain::frames::{Place, Quadrant, ToolKey};
use crate::domain::{AuthoredPost, NetworkId, Post, Profile};

fn agent() -> Profile {
    Profile::new_agent("agent_ada", "Ada", "@ada", "Analyst")
}

fn frame() -> AuthoredPost {
    let post = Post::create("post_frame", "net_work", "user_main", "What do I do first this week?").unwrap();
    AuthoredPost::new(post, Profile::new_primary("user_main", "Sam", "@sam"))
}

fn kind() -> JobKind {
    JobKind::Frame { parent: frame(), tool: ToolKey::Eisenhower, place: Place::Quadrant(Quadrant::TopRight), so_far: String::new() }
}

#[test]
fn the_prompt_names_the_tool_the_question_and_the_slot() {
    let prompt = kind().user_prompt(&agent());
    assert!(prompt.contains(&DialecticEngine::persona_user_prompt(&frame(), &agent())));
    assert!(prompt.contains("Eisenhower matrix") && prompt.contains("\"What do I do first this week?\"") && prompt.contains("important but not urgent"), "{prompt}");
}

#[test]
fn the_reply_holds_the_slot_it_was_asked_for() {
    let job = EngineJob { kind: kind(), agent: agent(), network: NetworkId::new("net_work"), context: PromptContext::default(), plan: EnginePlan::from_client(LlmClient::new(LlmSettings::default())), tools: None, roll: 0 };
    let outcome = DialecticEngine::run_engine_job(job);
    assert_eq!(outcome.reply.reply_to_id.as_ref().map(|id| id.as_str()), Some("post_frame"));
    assert_eq!(outcome.reply.extras.slot.map(|slot| slot.place), Some(Place::Quadrant(Quadrant::TopRight)));
}

#[test]
fn a_levels_frame_shows_the_agent_the_levels_so_far() {
    let so_far = "Work one level at a time and build on the levels so far. The answer: \"Hire now\".".to_string();
    let job = JobKind::Frame { parent: frame(), tool: ToolKey::MintoPyramid, place: Place::Rung(1), so_far: so_far.clone() };
    let prompt = job.user_prompt(&agent());
    assert!(prompt.contains("Minto pyramid") && prompt.contains("supports the answer") && prompt.ends_with(&so_far), "{prompt}");
}
