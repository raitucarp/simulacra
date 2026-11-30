//! Every badge with the count it takes: seven families in four tiers and seven in two.

use super::{Badge, Family, Tier};

const fn tiered(family: Family, goals: [u32; 4]) -> [Badge; 4] {
    [
        Badge { family, tier: Tier::Bronze, goal: goals[0] },
        Badge { family, tier: Tier::Silver, goal: goals[1] },
        Badge { family, tier: Tier::Gold, goal: goals[2] },
        Badge { family, tier: Tier::Platinum, goal: goals[3] },
    ]
}

const fn paired(family: Family, (bronze, gold): (u32, u32)) -> [Badge; 2] {
    [Badge { family, tier: Tier::Bronze, goal: bronze }, Badge { family, tier: Tier::Gold, goal: gold }]
}

const TIERED: [[Badge; 4]; 7] = [
    tiered(Family::Wordsmith, [10, 50, 250, 1_000]),
    tiered(Family::Conversation, [10, 50, 200, 800]),
    tiered(Family::Diarist, [3, 20, 100, 365]),
    tiered(Family::Recall, [5, 30, 120, 400]),
    tiered(Family::DeepWork, [5, 25, 100, 400]),
    tiered(Family::Grove, [4, 25, 100, 500]),
    tiered(Family::Steady, [7, 30, 100, 365]),
];

const PAIRED: [[Badge; 2]; 7] = [
    paired(Family::Rooted, (20, 250)),
    paired(Family::Librarian, (1, 25)),
    paired(Family::OpenMind, (1, 20)),
    paired(Family::Forecaster, (1, 25)),
    paired(Family::Debater, (1, 20)),
    paired(Family::Gardener, (1, 25)),
    paired(Family::Questioner, (1, 25)),
];

/// Number of badges.
const COUNT: usize = TIERED.len() * 4 + PAIRED.len() * 2;

/// Every badge, family by family.
pub const BADGES: [Badge; COUNT] = {
    let mut all = [TIERED[0][0]; COUNT];
    let mut at = 0;
    while at < COUNT {
        let tiered = TIERED.len() * 4;
        all[at] = if at < tiered { TIERED[at / 4][at % 4] } else { PAIRED[(at - tiered) / 2][(at - tiered) % 2] };
        at += 1;
    }
    all
};

/// The badge with `id`.
pub fn badge(id: &str) -> Option<Badge> {
    BADGES.iter().copied().find(|badge| badge.id() == id)
}
