//! The forest: every completed Pomodoro is a tree. A tree keeps growing in the days after it
//! was planted, also while the user rests, and stands in the season it was planted in.

use super::pomodoro::PomodoroCycle;
use crate::domain::document::keyed::keyed_enum;
use jiff::civil::Date;

keyed_enum! {
    /// A season, by the month (as north of the equator).
    Season {
        Spring => "spring",
        Summer => "summer",
        Autumn => "autumn",
        Winter => "winter",
    }
}

impl Season {
    pub const fn of_month(month: i8) -> Self {
        match month {
            3..=5 => Self::Spring,
            6..=8 => Self::Summer,
            9..=11 => Self::Autumn,
            _ => Self::Winter,
        }
    }
}

/// Growth stages of a tree: bare ground or a seed, then a full crown.
pub const STAGES: u8 = 5;
/// The stage of a fully grown tree.
pub const FULL_STAGE: u8 = STAGES - 1;
/// The stage a tree is planted at, and days it takes to grow one more.
const PLANTED_STAGE: u8 = 1;
const DAYS_PER_STAGE: i64 = 3;
/// A long work period plants a stronger sapling.
const LONG_MINUTES: u32 = 45;

/// A planted tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    pub cycle: PomodoroCycle,
    pub season: Season,
    /// `0..STAGES`.
    pub stage: u8,
}

/// The growth of a tree planted on `planted` with `minutes` of focus, seen on `today`.
pub fn growth(planted: Date, minutes: u32, today: Date) -> u8 {
    let days = i64::from((today - planted).get_days().max(0));
    let start = PLANTED_STAGE + u8::from(minutes >= LONG_MINUTES);
    let grown = u8::try_from(days / DAYS_PER_STAGE).unwrap_or(FULL_STAGE);
    start.saturating_add(grown).min(FULL_STAGE)
}

/// A month of the forest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grove {
    /// First day of the month.
    pub month: Date,
    pub trees: Vec<Tree>,
}

/// The trees of `cycles` by month, newest month first, oldest tree first within a month.
pub fn groves(cycles: &[PomodoroCycle], today: Date) -> Vec<Grove> {
    let mut sorted: Vec<&PomodoroCycle> = cycles.iter().collect();
    sorted.sort_by_key(|cycle| cycle.ended_at);
    let mut groves: Vec<Grove> = Vec::new();
    for cycle in sorted {
        let month = cycle.day.first_of_month();
        let tree = Tree { season: Season::of_month(cycle.day.month()), stage: growth(cycle.day, cycle.minutes, today), cycle: cycle.clone() };
        match groves.last_mut().filter(|grove| grove.month == month) {
            Some(grove) => grove.trees.push(tree),
            None => groves.push(Grove { month, trees: vec![tree] }),
        }
    }
    groves.reverse();
    groves
}
