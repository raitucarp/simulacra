//! The five loci of each memory-palace room on its 160×120 canvas, which a generated room must
//! keep in place (copied from `src/domain/learning/palace/rooms.rs`; keep both in step).

/// The canvas the landmark coordinates are given on.
pub const PALACE_CANVAS: (f64, f64) = (160.0, 120.0);

/// A landmark: its name and position on [`PALACE_CANVAS`].
pub type Landmark = (&'static str, u32, u32);

const HALL: [Landmark; 5] = [("door", 24, 62), ("mirror", 54, 44), ("chandelier", 80, 20), ("bench", 108, 85), ("clock", 136, 54)];
const LIBRARY: [Landmark; 5] = [("ladder", 24, 64), ("shelf", 55, 40), ("globe", 84, 80), ("lamp", 112, 28), ("armchair", 139, 77)];
const GARDEN: [Landmark; 5] = [("gate", 20, 72), ("tree", 50, 34), ("fountain", 82, 82), ("bench", 114, 82), ("birdhouse", 138, 42)];
const KITCHEN: [Landmark; 5] = [("stove", 25, 72), ("shelf", 54, 32), ("table", 82, 85), ("sink", 114, 76), ("window", 136, 36)];
const STUDY: [Landmark; 5] = [("bookcase", 23, 56), ("painting", 54, 34), ("desk", 84, 78), ("plant", 114, 84), ("window", 136, 40)];
const STAIRWELL: [Landmark; 5] = [("step", 24, 98), ("banister", 54, 66), ("portrait", 86, 31), ("landing", 118, 43), ("window", 140, 20)];

/// The landmarks of `room` (empty for an unknown room).
pub fn landmarks(room: &str) -> &'static [Landmark] {
    match room {
        "hall" => &HALL,
        "library" => &LIBRARY,
        "garden" => &GARDEN,
        "kitchen" => &KITCHEN,
        "study" => &STUDY,
        "stairwell" => &STAIRWELL,
        _ => &[],
    }
}

/// The landmarks of a `palace/<room>` key (empty for any other key).
pub fn landmarks_of_key(key: &str) -> &'static [Landmark] {
    key.strip_prefix("palace/").map_or(&[], |room| landmarks(room.rsplit('/').next().unwrap_or(room)))
}
