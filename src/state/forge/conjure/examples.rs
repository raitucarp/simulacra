//! The illustrated example chips above the prompt box. Each fills the box with a starter
//! (`conjure.example.<key>.prompt`) and leans the offline fallback towards a class.

use crate::domain::archetype::ArchetypeClass;

/// One example chip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleChip {
    Mentor,
    Rival,
    Muse,
    Skeptic,
    Historian,
    Questioner,
}

const I18N_GROUP: &str = "conjure.example";

impl ExampleChip {
    pub const ALL: [Self; 6] = [Self::Mentor, Self::Rival, Self::Muse, Self::Skeptic, Self::Historian, Self::Questioner];

    /// Stable key (locale keys, art keys, element ids).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Mentor => "mentor",
            Self::Rival => "rival",
            Self::Muse => "muse",
            Self::Skeptic => "skeptic",
            Self::Historian => "historian",
            Self::Questioner => "questioner",
        }
    }

    /// The thinker class the offline fallback starts from.
    pub const fn class(self) -> ArchetypeClass {
        match self {
            Self::Mentor => ArchetypeClass::CompassionateMentor,
            Self::Rival => ArchetypeClass::ContrarianTrickster,
            Self::Muse => ArchetypeClass::ExistentialPoet,
            Self::Skeptic => ArchetypeClass::EmpiricalScientist,
            Self::Historian => ArchetypeClass::StoicSage,
            Self::Questioner => ArchetypeClass::SocraticGadfly,
        }
    }

    /// i18n key of the chip's label.
    pub fn label_key(self) -> String {
        format!("{I18N_GROUP}.{}.label", self.key())
    }

    /// i18n key of the starter it puts in the prompt box.
    pub fn prompt_key(self) -> String {
        format!("{I18N_GROUP}.{}.prompt", self.key())
    }

    /// The chip whose word appears in `text` (the fallback's hint when no chip was picked).
    pub fn mentioned_in(text: &str) -> Option<Self> {
        let lower = text.to_lowercase();
        Self::ALL.into_iter().find(|chip| lower.contains(chip.key()))
    }
}
