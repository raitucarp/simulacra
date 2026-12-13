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
/// Key of the "What should we call you?" step (U-59), with the name and handle fields.
pub const NAME_STEP: &str = "name";

/// The name step, offered second while the user still has the example name.
const NAME: TourStep = TourStep { key: NAME_STEP, art: GuideArt::Settings("general") };

/// The tour, in order, without the name step.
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

/// The tour, with the name step second when `asks_name`.
pub fn tour(asks_name: bool) -> Vec<TourStep> {
    let (first, rest) = TOUR.split_at(1);
    first.iter().chain(asks_name.then_some(&NAME)).chain(rest).copied().collect()
}

/// The step `offset` places from `step`, kept within a tour of `len` steps.
pub fn step_after(step: usize, offset: isize, len: usize) -> usize {
    step.saturating_add_signed(offset).min(len.saturating_sub(1))
}

/// What the tour shows: its steps (the name step only while it is asked, U-59), the one
/// showing, and the panels of the steps that have one.
pub struct TourView {
    pub step: usize,
    pub steps: Vec<TourStep>,
    pub connect: super::ConnectView,
    pub name: Option<super::NameView>,
}
