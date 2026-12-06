//! The studio's pictures: each operator family's, and the Lighting, Overlays and World tabs'.

use super::StudioTab;
use crate::domain::text_ops::Family;
use crate::ui::illustration::{Illustration, StudioArt};
use gpui_kit::Pixels;

/// The picture of `family`.
pub fn family_art(family: Family) -> StudioArt {
    match family {
        Family::Shape => StudioArt::Shape,
        Family::Grammar => StudioArt::Grammar,
        Family::Figure => StudioArt::Figure,
        Family::Constraint => StudioArt::Constraint,
        Family::Chance => StudioArt::Chance,
        Family::Material => StudioArt::Material,
        Family::Camera => StudioArt::Camera,
    }
}

/// The picture heading a tab (the Modifiers tab has the families' instead).
pub fn tab_art(tab: StudioTab) -> Option<StudioArt> {
    match tab {
        StudioTab::Modifiers => None,
        StudioTab::Material => Some(StudioArt::Material),
        StudioTab::Lighting => Some(StudioArt::Lighting),
        StudioTab::Camera => Some(StudioArt::Camera),
        StudioTab::World => Some(StudioArt::World),
        StudioTab::Overlays => Some(StudioArt::Overlays),
    }
}

/// `art` drawn `width` wide.
pub fn picture(art: StudioArt, width: Pixels) -> Illustration {
    Illustration::asset(art.path(), StudioArt::KIND).width(width)
}
