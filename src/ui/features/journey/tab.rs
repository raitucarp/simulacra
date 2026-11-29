//! The tabs of the Journey screen.

use crate::ui::icons::LucideIcon;

/// One tab of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum JourneyTab {
    #[default]
    Character,
    Quests,
    Cabinet,
    Pomodoro,
    Forest,
}

impl JourneyTab {
    pub const ALL: [Self; 5] = [Self::Character, Self::Quests, Self::Cabinet, Self::Pomodoro, Self::Forest];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Character => "character",
            Self::Quests => "quests",
            Self::Cabinet => "cabinet",
            Self::Pomodoro => "pomodoro",
            Self::Forest => "forest",
        }
    }

    pub const fn icon(self) -> LucideIcon {
        match self {
            Self::Character => LucideIcon::User,
            Self::Quests => LucideIcon::Compass,
            Self::Cabinet => LucideIcon::Trophy,
            Self::Pomodoro => LucideIcon::Timer,
            Self::Forest => LucideIcon::Sprout,
        }
    }

    /// Locale key of its label.
    pub fn label_key(self) -> String {
        format!("journey.tab.{}", self.key())
    }
}
