//! Journey choices (WS4): the class of the character sheet and how the cadence card draws
//! the year.

use super::super::choice::choice_enum;

choice_enum! {
    /// How the user pictures their journey. Titles and a quest line only; it changes nothing
    /// that is earned.
    JourneyClass, default: Scholar,
    [
        Scholar => "scholar", Sage => "sage", Artisan => "artisan", Orator => "orator", Explorer => "explorer", Gardener => "gardener",
    ]
}

choice_enum! {
    /// How the activity card of the right sidebar shows the days.
    CadenceView, default: Grid,
    [
        /// The year as a grid of days.
        Grid => "grid",
        /// A tree per day, months as groves.
        Forest => "forest",
        /// A flower per day.
        Garden => "garden",
        /// A building per week, its days as windows.
        Skyline => "skyline",
        /// Stars, joined where days follow each other.
        Constellation => "constellation",
        /// The year as rings.
        Rings => "rings",
    ]
}
