use super::{AgentsStatus, GenerationQueue, StatusInputs};
use crate::domain::ProfileId;

fn ready() -> StatusInputs {
    StatusInputs { has_key: true, failing: false, autonomy: true, quiet: false }
}

#[test]
fn the_first_reason_that_holds_agents_back_wins() {
    assert_eq!(AgentsStatus::of(ready()), AgentsStatus::Live);
    assert_eq!(AgentsStatus::of(StatusInputs { quiet: true, ..ready() }), AgentsStatus::Quiet);
    assert_eq!(AgentsStatus::of(StatusInputs { autonomy: false, quiet: true, ..ready() }), AgentsStatus::AskOnly);
    assert_eq!(AgentsStatus::of(StatusInputs { failing: true, autonomy: false, ..ready() }), AgentsStatus::Failing);
    assert_eq!(AgentsStatus::of(StatusInputs { has_key: false, failing: true, ..ready() }), AgentsStatus::NoModel);
    assert_eq!(AgentsStatus::of(StatusInputs::default()), AgentsStatus::NoModel, "a fresh vault has no model");
}

#[test]
fn only_a_connected_model_answers_and_only_live_agents_post_alone() {
    assert!(!AgentsStatus::NoModel.can_answer() && AgentsStatus::AskOnly.can_answer() && AgentsStatus::Quiet.can_answer());
    assert!(AgentsStatus::Live.posts_on_its_own() && !AgentsStatus::Quiet.posts_on_its_own() && !AgentsStatus::AskOnly.posts_on_its_own());
    assert!(AgentsStatus::NoModel.needs_attention() && AgentsStatus::Failing.needs_attention() && !AgentsStatus::Live.needs_attention());
}

#[test]
fn the_queue_names_who_is_writing() {
    let mut queue = GenerationQueue::new(4, 2);
    for id in ["ada", "bo", "cy"] {
        queue.enqueue(ProfileId::new(id));
    }
    queue.start_next();
    queue.start_next();
    let mut writing: Vec<String> = queue.in_flight().map(|id| id.as_str().to_string()).collect();
    writing.sort();
    assert_eq!(writing, ["ada", "bo"]);
    assert_eq!(queue.pending_len(), 1);
}
