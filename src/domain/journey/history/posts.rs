//! Events of the user's posts: thoughts and replies, garden stages, changes of mind and
//! answered questions. Reposts, imported passages and feelings (mood is never scored) earn
//! nothing.

use super::Gatherer;
use crate::domain::journey::event::EventKind;
use crate::domain::journey::tally::EVERGREEN_STAGE;
use crate::domain::post::garden::{GardenNote, Maturity};
use crate::domain::post::PostOrigin;
use crate::domain::Post;

const BUDDING_STAGE: u32 = 1;
/// Marks a question of "Ask the room" whose answer was accepted.
const ROOM_PREFIX: &str = "room:";

pub(super) fn gather(posts: &[&Post], gatherer: &mut Gatherer<'_>) {
    for post in posts {
        if counts_as_written(post) {
            let kind = if post.is_reply() { EventKind::Reply } else { EventKind::Post };
            gatherer.add(kind, post.id.as_str(), post.created_at);
        }
        if let Some(note) = post.extras.garden {
            garden(post, note, gatherer);
        }
        if let Some(change) = &post.extras.mind_change {
            gatherer.add(EventKind::Belief, post.id.as_str(), change.at);
        }
        if let Some(answered) = &post.extras.answered {
            gatherer.add(EventKind::Answer, post.id.as_str(), answered.at);
        }
        if post.extras.question.as_ref().is_some_and(|question| question.accepted.is_some()) {
            gatherer.add(EventKind::Answer, &format!("{ROOM_PREFIX}{}", post.id), post.created_at);
        }
    }
}

fn counts_as_written(post: &Post) -> bool {
    !post.is_instant_repost() && post.extras.origin != Some(PostOrigin::Import) && !post.kind.is_feeling()
}

/// A note grown to budding or evergreen (an evergreen one was budding too).
fn garden(post: &Post, note: GardenNote, gatherer: &mut Gatherer<'_>) {
    let at = note.tended_at.unwrap_or(note.planted_at);
    let stages: &[(Maturity, u32)] = match note.maturity {
        Maturity::Seed => &[],
        Maturity::Budding => &[(Maturity::Budding, BUDDING_STAGE)],
        Maturity::Evergreen => &[(Maturity::Budding, BUDDING_STAGE), (Maturity::Evergreen, EVERGREEN_STAGE)],
    };
    for (stage, amount) in stages {
        gatherer.add_with(EventKind::Garden, &format!("{}:{}", post.id, stage.key()), at, *amount, None);
    }
}
