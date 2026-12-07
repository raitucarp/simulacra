//! The pictures of "Agent from a description", one variant per file of `illustrations/conjure/`.

use super::keys::{IllustrationKind, ILLUSTRATION_EXT, ILLUSTRATION_ROOT};
use crate::state::forge::conjure::ExampleChip;

art_keys! {
    /// The sheet's hero, one picture per example chip, the panel mode, the no-key explainer
    /// and the "new agent born" celebration.
    ConjureArt in "conjure" as TraitCard {
        Hero => "hero", Mentor => "mentor", Rival => "rival", Muse => "muse", Skeptic => "skeptic",
        Historian => "historian", Questioner => "questioner", Panel => "panel", NoKey => "no_key", Born => "born",
    }
}

impl ConjureArt {
    /// The picture of an example chip.
    pub const fn example(chip: ExampleChip) -> Self {
        match chip {
            ExampleChip::Mentor => Self::Mentor,
            ExampleChip::Rival => Self::Rival,
            ExampleChip::Muse => Self::Muse,
            ExampleChip::Skeptic => Self::Skeptic,
            ExampleChip::Historian => Self::Historian,
            ExampleChip::Questioner => Self::Questioner,
        }
    }
}
