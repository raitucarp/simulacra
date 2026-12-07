//! Frames: an agent asked to fill a slot reads what the tool asks there, and its reply (even
//! offline) holds that slot.

use super::kind::JobKind;
use super::*;
use crate::agent::runtime::EnginePlan;
use crate::agent::{LlmClient, LlmSettings};
use crate::domain::frames::{FillContext, Place, Quadrant, ToolKey};
use crate::domain::{AuthoredPost, NetworkId, Post, Profile};

fn agent() -> Profile {
    Profile::new_agent("agent_ada", "Ada", "@ada", "Analyst")
}

fn frame() -> AuthoredPost {
    let post = Post::create("post_frame", "net_work", "user_main", "What do I do first this week?").unwrap();
    AuthoredPost::new(post, Profile::new_primary("user_main", "Sam", "@sam"))
}

fn kind() -> JobKind {
    JobKind::Frame { parent: frame(), tool: ToolKey::Eisenhower, place: Place::Quadrant(Quadrant::TopRight), context: FillContext::default(), so_far: String::new(), known: Vec::new() }
}

#[test]
fn a_child_piece_is_asked_with_its_path_and_lands_under_its_parent() {
    let place = Place::Branch { parent: Some(crate::domain::PostId::new("post_branch")) };
    let context = FillContext { above: vec!["Why is churn up?".into()], beside: vec!["Price rose".into()], before: Vec::new() };
    let kind = JobKind::Frame { parent: frame(), tool: ToolKey::IssueTree, place: place.clone(), context, so_far: String::new(), known: Vec::new() };
    let prompt = kind.user_prompt(&agent());
    assert!(prompt.contains("issue tree") && prompt.contains("It goes under \"Why is churn up?\"") && prompt.contains("\"Price rose\""), "{prompt}");
    let job = EngineJob { kind, agent: agent(), network: NetworkId::new("net_work"), context: PromptContext::default(), plan: EnginePlan::from_client(LlmClient::new(LlmSettings::default())), tools: None, roll: 0 };
    assert_eq!(DialecticEngine::run_engine_job(job).reply.extras.slot.map(|slot| slot.place), Some(place));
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
fn a_table_cell_prompt_carries_its_option_and_criterion() {
    let context = "The option is \"Rent\". The criterion is \"Cost\".".to_string();
    let kind = JobKind::Frame { parent: frame(), tool: ToolKey::DecisionMatrix, place: Place::Cell { row: 1, col: 1 }, context: Default::default(), so_far: context.clone(), known: Vec::new() };
    let prompt = kind.user_prompt(&agent());
    assert!(prompt.ends_with(&context) && prompt.contains("one-line reason"), "{prompt}");
}

#[test]
fn on_a_map_the_agent_sees_the_pieces_and_its_link_line_becomes_a_suggestion() {
    let known = vec![(crate::domain::PostId::new("p_morale"), "Team morale".to_string())];
    let job = JobKind::Frame { parent: frame(), tool: ToolKey::ReinforcingLoop, place: Place::Node, context: FillContext::default(), so_far: String::new(), known };
    let prompt = job.user_prompt(&agent());
    assert!(prompt.contains("1. Team morale") && prompt.contains("LINK: to 2"), "{prompt}");
    let reply = job.post(agent(), NetworkId::new("net_work"), "Output\nWhy: morale drives it.\nLINK: from 1, +, because happier teams ship more".into(), Default::default());
    assert_eq!(reply.content, "Output\nWhy: morale drives it.");
    let slot = reply.extras.slot.expect("a slot");
    let suggestion = slot.suggests.expect("a suggestion");
    assert_eq!((suggestion.other.as_str(), suggestion.outward, suggestion.sign), ("p_morale", false, Some(crate::domain::frames::Sign::Plus)));
    assert_eq!(suggestion.why, "happier teams ship more");
}

#[test]
fn a_levels_frame_shows_the_agent_the_levels_so_far() {
    let so_far = "Work one level at a time and build on the levels so far. The answer: \"Hire now\".".to_string();
    let job = JobKind::Frame { parent: frame(), tool: ToolKey::MintoPyramid, place: Place::Rung(1), context: FillContext::default(), so_far: so_far.clone(), known: Vec::new() };
    let prompt = job.user_prompt(&agent());
    assert!(prompt.contains("Minto pyramid") && prompt.contains("supports the answer") && prompt.ends_with(&so_far), "{prompt}");
}

#[test]
fn a_step_is_asked_after_what_the_steps_before_it_hold() {
    let so_far = "Build on what the steps before it hold, in order:\n- Observe: \"Sign-ups fell.\"".to_string();
    let kind = JobKind::Frame { parent: frame(), tool: ToolKey::OodaLoop, place: Place::Step(1), context: FillContext::default(), so_far: so_far.clone(), known: Vec::new() };
    let prompt = kind.user_prompt(&agent());
    assert!(prompt.contains("OODA loop") && prompt.ends_with(&so_far), "{prompt}");
    let first = JobKind::Frame { parent: frame(), tool: ToolKey::OodaLoop, place: Place::Step(0), context: FillContext::default(), so_far: String::new(), known: Vec::new() };
    assert!(!first.user_prompt(&agent()).ends_with("\n\n"), "nothing is added before the first step");
}
