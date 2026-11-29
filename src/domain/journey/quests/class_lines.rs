//! The classes' own lines: three stations each, in step with what the class is drawn to. A
//! line opens when its class is chosen and keeps its place when the class changes.

use super::{Next, Objective, QuestNode, Scene};
use crate::domain::journey::metric::Metric as M;

const fn goal(metric: M, count: u32) -> Objective {
    Objective::new(metric, count)
}

pub const SCHOLAR: &[QuestNode] = &[
    QuestNode { id: "scholar_1", objectives: &[goal(M::Reviews, 1), goal(M::Imports, 1)], next: Next::Then("scholar_2"), reward: 40, place: (0, 1), scene: Scene::Atlas },
    QuestNode { id: "scholar_2", objectives: &[goal(M::Cards, 8)], next: Next::Then("scholar_3"), reward: 70, place: (1, 1), scene: Scene::Mountain },
    QuestNode { id: "scholar_3", objectives: &[goal(M::Goals, 2), goal(M::Reviews, 6)], next: Next::End, reward: 120, place: (2, 1), scene: Scene::Atlas },
];

pub const SAGE: &[QuestNode] = &[
    QuestNode { id: "sage_1", objectives: &[goal(M::Journal, 1)], next: Next::Then("sage_2"), reward: 40, place: (0, 1), scene: Scene::Forest },
    QuestNode { id: "sage_2", objectives: &[goal(M::Minds, 2)], next: Next::Then("sage_3"), reward: 70, place: (1, 1), scene: Scene::Crossing },
    QuestNode { id: "sage_3", objectives: &[goal(M::Answers, 2), goal(M::Journal, 5)], next: Next::End, reward: 120, place: (2, 1), scene: Scene::River },
];

pub const ARTISAN: &[QuestNode] = &[
    QuestNode { id: "artisan_1", objectives: &[goal(M::Pomodoros, 1)], next: Next::Then("artisan_2"), reward: 40, place: (0, 1), scene: Scene::BlankPage },
    QuestNode { id: "artisan_2", objectives: &[goal(M::Posts, 5), goal(M::Tasks, 3)], next: Next::Then("artisan_3"), reward: 70, place: (1, 1), scene: Scene::City },
    QuestNode { id: "artisan_3", objectives: &[goal(M::FocusMinutes, 240), goal(M::Garden, 1)], next: Next::End, reward: 120, place: (2, 1), scene: Scene::Forest },
];

pub const ORATOR: &[QuestNode] = &[
    QuestNode { id: "orator_1", objectives: &[goal(M::Replies, 2)], next: Next::Then("orator_2"), reward: 40, place: (0, 1), scene: Scene::City },
    QuestNode { id: "orator_2", objectives: &[goal(M::Debates, 1)], next: Next::Then("orator_3"), reward: 70, place: (1, 1), scene: Scene::City },
    QuestNode { id: "orator_3", objectives: &[goal(M::Replies, 12), goal(M::Posts, 6)], next: Next::End, reward: 120, place: (2, 1), scene: Scene::River },
];

pub const EXPLORER: &[QuestNode] = &[
    QuestNode { id: "explorer_1", objectives: &[goal(M::Imports, 1), goal(M::Posts, 2)], next: Next::Then("explorer_2"), reward: 40, place: (0, 1), scene: Scene::Compass },
    QuestNode { id: "explorer_2", objectives: &[goal(M::ActiveDays, 4)], next: Next::Then("explorer_3"), reward: 70, place: (1, 1), scene: Scene::River },
    QuestNode { id: "explorer_3", objectives: &[goal(M::Minds, 2), goal(M::FocusMinutes, 120)], next: Next::End, reward: 120, place: (2, 1), scene: Scene::Mountain },
];

pub const GARDENER: &[QuestNode] = &[
    QuestNode { id: "gardener_1", objectives: &[goal(M::Posts, 3)], next: Next::Then("gardener_2"), reward: 40, place: (0, 1), scene: Scene::BlankPage },
    QuestNode { id: "gardener_2", objectives: &[goal(M::Garden, 1)], next: Next::Then("gardener_3"), reward: 70, place: (1, 1), scene: Scene::Forest },
    QuestNode { id: "gardener_3", objectives: &[goal(M::Garden, 3), goal(M::Pomodoros, 4)], next: Next::End, reward: 120, place: (2, 1), scene: Scene::Forest },
];
