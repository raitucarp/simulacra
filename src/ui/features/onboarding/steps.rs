//! The steps of the tour: an illustration, a title and one line each.

use crate::ui::features::data::tr;
use crate::ui::features::guides::GuideArt;
use crate::ui::illustration::{GuideKey, GuidePose, SpotKey};

/// Prefix of every step's text keys.
const KEY_PREFIX: &str = "onboarding.step";

/// One step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TourStep {
    pub key: &'static str,
    pub art: GuideArt,
}

/// Key of the "Connect a model" step, which also shows the model, the test and the switch.
pub const CONNECT_STEP: &str = "connect";

/// The tour, in order.
pub const TOUR: [TourStep; 7] = [
    TourStep { key: "welcome", art: GuideArt::Owl(GuidePose::Cheer) },
    TourStep { key: "write", art: GuideArt::Guide(GuideKey::Compose) },
    TourStep { key: "thinkers", art: GuideArt::Settings("agents") },
    TourStep { key: CONNECT_STEP, art: GuideArt::Settings("ai_models") }, // U-21
    TourStep { key: "keep", art: GuideArt::Spot(SpotKey::Reading) },
    TourStep { key: "remember", art: GuideArt::Spot(SpotKey::Memory) },
    TourStep { key: "help", art: GuideArt::Owl(GuidePose::Point) },
];

impl TourStep {
    /// Text key of one part (`title`, `body`).
    pub fn text_key(self, part: &str) -> String {
        format!("{KEY_PREFIX}.{}.{part}", self.key)
    }

    pub fn title(self) -> String {
        tr(&self.text_key("title"))
    }

    pub fn body(self) -> String {
        tr(&self.text_key("body"))
    }
}

/// The step `offset` places from `step`, kept within the tour.
pub fn step_after(step: usize, offset: isize) -> usize {
    step.saturating_add_signed(offset).min(TOUR.len() - 1)
}
