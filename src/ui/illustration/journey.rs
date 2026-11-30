//! Typed keys of the Journey art (WS4, `illustrations/journey/`): badges, trophies, class
//! emblems, quest scenes, the trees of the forest, the flowers of the garden, the roofs of
//! the skyline and the Pomodoro scenes. [`JourneyArt::all`] lists every piece, so a test can
//! check that none is missing.

use super::keys::{IllustrationKind, ILLUSTRATION_EXT, ILLUSTRATION_ROOT};
use crate::domain::activity::MAX_ACTIVITY_LEVEL;
use crate::domain::journey::badges::{Badge, BADGES};
use crate::domain::journey::forest::{Season, STAGES};
use crate::domain::journey::pomodoro::Stage;
use crate::domain::journey::quests::Scene;
use crate::domain::journey::{Award, Trophy};
use crate::domain::preferences::{Choice, JourneyClass};

/// Flower species of the garden view.
const SPECIES: [&str; 3] = ["daisy", "tulip", "rose"];

/// One piece of Journey art.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JourneyArt {
    Badge(Badge),
    Trophy(Trophy),
    /// The emblem of a class.
    Emblem(JourneyClass),
    Scene(Scene),
    /// A tree of a season at a growth stage.
    Tree(Season, u8),
    /// A flower by a species number and an activity level (0: bare soil).
    Flower(usize, u8),
    /// The roof of a week's building by its level.
    Roof(u8),
    Pomodoro(Stage),
}

impl From<Award> for JourneyArt {
    fn from(award: Award) -> Self {
        match award {
            Award::Badge(badge) => Self::Badge(badge),
            Award::Trophy(trophy) => Self::Trophy(trophy),
        }
    }
}

impl JourneyArt {
    /// Illustration key under `journey/`.
    fn stem(self) -> String {
        match self {
            Self::Badge(badge) => format!("badges/{}", badge.id()),
            Self::Trophy(trophy) => format!("trophies/{}", trophy.key()),
            Self::Emblem(class) => format!("emblems/{}", class.key()),
            Self::Scene(scene) => format!("scenes/{}", scene.key()),
            Self::Tree(season, stage) => format!("trees/{}_{}", season.key(), stage.min(STAGES - 1)),
            Self::Flower(_, 0) => "flowers/soil".to_string(),
            Self::Flower(species, level) => format!("flowers/{}_{}", SPECIES[species % SPECIES.len()], level.min(MAX_ACTIVITY_LEVEL)),
            Self::Roof(level) => format!("skyline/roof_{}", level.min(MAX_ACTIVITY_LEVEL)),
            Self::Pomodoro(stage) => format!("pomodoro/{}", stage.key()),
        }
    }

    /// Asset path: `illustrations/journey/<family>/<key>.svg`.
    pub fn path(self) -> String {
        format!("{ILLUSTRATION_ROOT}/journey/{}.{ILLUSTRATION_EXT}", self.stem())
    }

    /// Its family (canvas size).
    pub const fn kind(self) -> IllustrationKind {
        match self {
            Self::Scene(_) => IllustrationKind::Step,
            Self::Pomodoro(_) => IllustrationKind::Empty,
            _ => IllustrationKind::Journey,
        }
    }

    /// Every piece, one per asset file.
    pub fn all() -> Vec<Self> {
        let trees = Season::ALL.iter().flat_map(|season| (0..STAGES).map(|stage| Self::Tree(*season, stage)));
        let flowers = (0..SPECIES.len()).flat_map(|species| (1..=MAX_ACTIVITY_LEVEL).map(move |level| Self::Flower(species, level)));
        std::iter::once(Self::Flower(0, 0))
            .chain(BADGES.iter().copied().map(Self::Badge))
            .chain(Trophy::ALL.iter().copied().map(Self::Trophy))
            .chain(JourneyClass::ALL.iter().copied().map(Self::Emblem))
            .chain(Scene::ALL.iter().copied().map(Self::Scene))
            .chain(trees)
            .chain(flowers)
            .chain((0..=MAX_ACTIVITY_LEVEL).map(Self::Roof))
            .chain(Stage::ALL.map(Self::Pomodoro))
            .collect()
    }
}
