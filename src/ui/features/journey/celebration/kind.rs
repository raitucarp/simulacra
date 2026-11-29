//! What can be celebrated, its art and its words.

use crate::domain::journey::quests::QuestNode;
use crate::domain::journey::{Award, JourneyClass};
use crate::ui::features::journey::text::{award_name, class_title, quest_title, tr};
use crate::ui::illustration::JourneyArt;
use rust_i18n::t;

/// Something to celebrate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Celebration {
    /// A new level, as `class`.
    Level(u32, JourneyClass),
    Award(Award),
    Quest(&'static QuestNode),
}

impl Celebration {
    pub(super) fn art(self) -> JourneyArt {
        match self {
            Self::Level(_, class) => JourneyArt::Emblem(class),
            Self::Award(award) => award.into(),
            Self::Quest(node) => JourneyArt::Scene(node.scene),
        }
    }

    /// Heading and line of the card.
    pub fn words(self) -> (String, String) {
        match self {
            Self::Level(level, class) => (t!("journey.celebrate.level", level = level).to_string(), class_title(class, level)),
            Self::Award(award @ Award::Badge(_)) => (tr("journey.celebrate.badge"), award_name(award)),
            Self::Award(award @ Award::Trophy(_)) => (tr("journey.celebrate.trophy"), award_name(award)),
            Self::Quest(node) => (tr("journey.celebrate.quest"), quest_title(node)),
        }
    }
}
