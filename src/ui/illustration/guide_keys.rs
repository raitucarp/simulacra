//! The scenes of the visual guides, one variant per file of `illustrations/guides/`.

use super::keys::{IllustrationKind, ILLUSTRATION_EXT, ILLUSTRATION_ROOT};

art_keys! {
    /// Scene of a visual guide ("How this works" cards, the tour, coach marks).
    GuideKey in "guides" as TraitCard {
        Timeline => "timeline", Saved => "saved", Forge => "forge", Insights => "insights", Tasks => "tasks",
        Search => "search", Compose => "compose", Views => "views", Heatmap => "heatmap", Mood => "mood", Publish => "publish", Properties => "properties",
        Timer => "timer", Grades => "grades", Filters => "filters", Schedule => "schedule", Rules => "rules", Frames => "frames", Workspaces => "workspaces", TextStudio => "text_studio", Alchemy => "alchemy", Versions => "versions",
        Canvas => "canvas", CanvasShelf => "canvas_shelf", CanvasConnect => "canvas_connect", CanvasArrange => "canvas_arrange", // research canvases
    }
}

art_keys! {
    /// The picture of a rule recipe (if-then posts), one per recipe.
    RecipeArt in "rules" as TraitCard {
        AnsweredDone => "answered_done", DraftsShelf => "drafts_shelf", QuietNudge => "quiet_nudge",
        EvergreenSeries => "evergreen_series", AskOnQuestion => "ask_on_question", QuotedNotify => "quoted_notify",
        WeeklyReview => "weekly_review", TempArchive => "temp_archive",
    }
}

art_keys! {
    /// The Text studio's pictures: one per operator family, then the Lighting, Overlays and
    /// World tabs.
    StudioArt in "studio" as TraitCard {
        Shape => "shape", Grammar => "grammar", Figure => "figure", Constraint => "constraint", Chance => "chance",
        Material => "material", Camera => "camera", Lighting => "lighting", Overlays => "overlays", World => "world",
    }
}

art_keys! {
    /// The welcome picture of a workspace, one per built-in.
    WorkspaceArt in "workspaces" as Empty {
        Write => "write", Think => "think", Shape => "shape", Map => "map",
        Know => "know", Agents => "agents", Publish => "publish", Automate => "automate",
    }
}
