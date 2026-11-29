//! The main storyline, "The Atlas of Thought": an unfinished atlas arrives with every page
//! blank, and each page draws itself as the reader thinks. Two branches on the way out, two
//! at the crossing and two endings, all original to Simulacra.
//!
//! ```text
//!                river_mouth → delta ┐             ┌ quiet_forest   ┐              ┌ open_atlas
//! blank_page → first_bearing         ├→ crossing → ┤                ├→ cartographer┤
//!                foothills → summit  ┘             └ city_of_voices ┘              └ gift_atlas
//! ```

use super::{Choice, Next, Objective, QuestNode, Scene};
use crate::domain::journey::metric::Metric as M;

const fn goal(metric: M, count: u32) -> Objective {
    Objective::new(metric, count)
}

const fn road(key: &'static str, leads_to: &'static str) -> Choice {
    Choice { key, leads_to }
}

/// The Atlas of Thought, from the blank page to its two endings.
pub const ATLAS: &[QuestNode] = &[
    QuestNode { id: "blank_page", objectives: &[goal(M::Posts, 1)], next: Next::Then("first_bearing"), reward: 30, place: (0, 1), scene: Scene::BlankPage },
    QuestNode {
        id: "first_bearing",
        objectives: &[goal(M::Writing, 3), goal(M::ActiveDays, 2)],
        next: Next::Choice(&[road("river", "river_mouth"), road("mountain", "foothills")]),
        reward: 50,
        place: (1, 1),
        scene: Scene::Compass,
    },
    QuestNode { id: "river_mouth", objectives: &[goal(M::Replies, 3)], next: Next::Then("delta"), reward: 60, place: (2, 0), scene: Scene::River },
    QuestNode { id: "delta", objectives: &[goal(M::Answers, 1), goal(M::Writing, 5)], next: Next::Then("crossing"), reward: 80, place: (3, 0), scene: Scene::River },
    QuestNode { id: "foothills", objectives: &[goal(M::Reviews, 2)], next: Next::Then("summit"), reward: 60, place: (2, 2), scene: Scene::Mountain },
    QuestNode { id: "summit", objectives: &[goal(M::Cards, 10), goal(M::Reviews, 3)], next: Next::Then("crossing"), reward: 80, place: (3, 2), scene: Scene::Mountain },
    QuestNode {
        id: "crossing",
        objectives: &[goal(M::Minds, 1), goal(M::ActiveDays, 3)],
        next: Next::Choice(&[road("forest", "quiet_forest"), road("city", "city_of_voices")]),
        reward: 100,
        place: (4, 1),
        scene: Scene::Crossing,
    },
    QuestNode { id: "quiet_forest", objectives: &[goal(M::FocusMinutes, 150), goal(M::Journal, 2)], next: Next::Then("cartographer"), reward: 120, place: (5, 0), scene: Scene::Forest },
    QuestNode { id: "city_of_voices", objectives: &[goal(M::Replies, 8), goal(M::Debates, 1)], next: Next::Then("cartographer"), reward: 120, place: (5, 2), scene: Scene::City },
    QuestNode {
        id: "cartographer",
        objectives: &[goal(M::Anything, 30), goal(M::ActiveDays, 7)],
        next: Next::Choice(&[road("open", "open_atlas"), road("gift", "gift_atlas")]),
        reward: 150,
        place: (6, 1),
        scene: Scene::Atlas,
    },
    QuestNode { id: "open_atlas", objectives: &[goal(M::Posts, 5), goal(M::Garden, 1)], next: Next::End, reward: 250, place: (7, 0), scene: Scene::Atlas },
    QuestNode { id: "gift_atlas", objectives: &[goal(M::Replies, 5), goal(M::Answers, 1)], next: Next::End, reward: 250, place: (7, 2), scene: Scene::Atlas },
];
