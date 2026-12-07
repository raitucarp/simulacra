//! The fixed places of the levels tools (`Shape::Levels`), top level first: each a
//! [`Place::Rung`] counted from the top. Keys name the words and pictures of each level;
//! rung numbers are persisted in pieces: never renumber one.

use crate::domain::frames::place::{Place, Region};

/// Ladder of inference, top rung first: what we do, down to the facts it started from.
pub(in crate::domain::frames) static LADDER_OF_INFERENCE: [Region; 7] = [
    Region::new(Place::Rung(0), "actions"),
    Region::new(Place::Rung(1), "beliefs"),
    Region::new(Place::Rung(2), "conclusions"),
    Region::new(Place::Rung(3), "assumptions"),
    Region::new(Place::Rung(4), "meanings"),
    Region::new(Place::Rung(5), "selected"),
    Region::new(Place::Rung(6), "data"),
];

/// Abstraction ladder, most abstract first: why above the problem as stated, how below it.
pub(in crate::domain::frames) static ABSTRACTION_LADDER: [Region; 5] = [
    Region::new(Place::Rung(0), "purpose"),
    Region::new(Place::Rung(1), "why"),
    Region::new(Place::Rung(2), "problem"),
    Region::new(Place::Rung(3), "how"),
    Region::new(Place::Rung(4), "act"),
];

/// Iceberg model, the visible event first, then what lies under the waterline.
pub(in crate::domain::frames) static ICEBERG: [Region; 4] = [
    Region::new(Place::Rung(0), "events"),
    Region::new(Place::Rung(1), "patterns"),
    Region::new(Place::Rung(2), "structures"),
    Region::new(Place::Rung(3), "models"),
];

/// Minto pyramid: the answer on top, its arguments, then the evidence under them.
pub(in crate::domain::frames) static MINTO_PYRAMID: [Region; 3] = [
    Region::new(Place::Rung(0), "answer"),
    Region::new(Place::Rung(1), "arguments"),
    Region::new(Place::Rung(2), "evidence"),
];

/// Second-order thinking: what follows at once, then after that, then after that.
pub(in crate::domain::frames) static SECOND_ORDER: [Region; 3] = [
    Region::new(Place::Rung(0), "first"),
    Region::new(Place::Rung(1), "second"),
    Region::new(Place::Rung(2), "third"),
];
