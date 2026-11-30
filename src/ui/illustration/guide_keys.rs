//! The scenes of the visual guides, one variant per file of `illustrations/guides/`.

use super::keys::{IllustrationKind, ILLUSTRATION_EXT, ILLUSTRATION_ROOT};

art_keys! {
    /// Scene of a visual guide ("How this works" cards, the tour, coach marks).
    GuideKey in "guides" as TraitCard {
        Timeline => "timeline", Saved => "saved", Forge => "forge", Insights => "insights", Tasks => "tasks",
        Search => "search", Compose => "compose", Views => "views", Heatmap => "heatmap", Mood => "mood",
        Timer => "timer", Grades => "grades", Filters => "filters", Schedule => "schedule",
    }
}
