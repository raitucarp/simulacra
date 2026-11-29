//! The scenes of the quests.

use crate::domain::document::keyed::keyed_enum;

keyed_enum! {
    /// The scene drawn beside a quest (`illustrations/journey/scenes/<key>.svg`).
    Scene {
        BlankPage => "blank_page",
        Compass => "compass",
        River => "river",
        Mountain => "mountain",
        Crossing => "crossing",
        Forest => "forest",
        City => "city",
        Atlas => "atlas",
    }
}
