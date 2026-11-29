//! [`GuideArt`]: the illustration of a guide, from whichever family has it.

use crate::ui::illustration::{EmptyKey, GuideKey, GuidePose, Illustration, IllustrationKind, SpotKey, ILLUSTRATION_EXT, ILLUSTRATION_ROOT};
use gpui_kit::Pixels;

/// Folder of the settings header art.
const SETTINGS_DIR: &str = "settings";

/// One illustration of the packs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideArt {
    /// Drawn for the guides.
    Guide(GuideKey),
    Spot(SpotKey),
    Empty(EmptyKey),
    /// Mnemo the owl.
    Owl(GuidePose),
    /// The header art of a settings category.
    Settings(&'static str),
}

impl GuideArt {
    /// Asset path of the Classic template.
    pub fn path(self) -> String {
        match self {
            Self::Guide(key) => key.path(),
            Self::Spot(key) => key.path(),
            Self::Empty(key) => key.path(),
            Self::Owl(pose) => pose.path(),
            Self::Settings(id) => format!("{ILLUSTRATION_ROOT}/{SETTINGS_DIR}/{id}.{ILLUSTRATION_EXT}"),
        }
    }

    const fn kind(self) -> IllustrationKind {
        match self {
            Self::Guide(_) => GuideKey::KIND,
            Self::Spot(_) => SpotKey::KIND,
            Self::Empty(_) => EmptyKey::KIND,
            Self::Owl(_) => GuidePose::KIND,
            Self::Settings(_) => IllustrationKind::TraitCard,
        }
    }

    /// The illustration `height` tall.
    pub fn illustration(self, height: Pixels) -> Illustration {
        Illustration::asset(self.path(), self.kind()).height(height)
    }
}
