//! U-15, U-17: the record of what AI had a hand in a post, its stable keys, and what Ask again repeats.

use super::made_with::*;
use super::Post;

#[test]
fn older_posts_are_asked_again_as_what_they_look_like() {
    let root = Post::create("p1", "n", "agent", "a thought").unwrap();
    assert_eq!(repeat_ask(&root), Some(AiAsk::NewPost { topic: String::new(), document: None }));
    let reply = Post { reply_to_id: Some(root.id.clone()), ..root.clone() };
    assert_eq!(repeat_ask(&reply), Some(AiAsk::Reply));
    let mut judged = reply.clone();
    judged.extras.made = Some(Box::new(MadeWithAi::of(AiAsk::Verdict)));
    assert_eq!(repeat_ask(&judged), None, "a verdict is judged again in the Arena");
}

#[test]
fn a_record_round_trips_with_stable_keys() {
    let made = MadeWithAi::of(AiAsk::NewPost { topic: "tides".into(), document: None }).on(Some(ModelRef::new("Gemini", "gemini-2.5-flash")));
    let json = serde_json::to_string(&made).unwrap();
    assert_eq!(json, r#"{"asked":{"kind":"new_post","topic":"tides"},"model":{"provider":"Gemini","model":"gemini-2.5-flash"}}"#);
    assert_eq!(serde_json::from_str::<MadeWithAi>(&json).unwrap(), made);
    assert_eq!(made.model.unwrap().label(), "Gemini · gemini-2.5-flash");
}

#[test]
fn a_blank_model_is_not_kept_and_only_runs_are_asked_again() {
    assert_eq!(MadeWithAi::of(AiAsk::Studio).on(Some(ModelRef::default())).model, None);
    assert!(AiAsk::Reply.can_ask_again() && AiAsk::Lens.can_ask_again());
    assert!(!AiAsk::Frame.can_ask_again() && !AiAsk::Verdict.can_ask_again() && !AiAsk::Studio.can_ask_again());
}
