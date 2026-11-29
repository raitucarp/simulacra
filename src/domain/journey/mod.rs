//! Journey (WS4): the user's progress told as a story. Everything here is pure: events with
//! their XP rules, levels, attributes, classes, badges, trophies, quests, the Pomodoro cycle
//! and the forest it plants. `docs/decisions/G1-journey.md` states the principles: gentle,
//! no losses, rest days instead of broken chains, computed on this computer only.
//!
//! - [`event`]: what happened (append-only, one per kind and source); [`xp`]: what it earns.
//! - [`state`]: the pure fold of every event into levels, attributes, tallies and rhythm.
//! - [`history`]: the events of what the vault already holds (backfill and reconciling).
//! - [`badges`], [`trophies`], [`quests`]: what can be earned and followed.
//! - [`pomodoro`], [`forest`]: the focus cycle and its trees.
//!
//! Journal entries, focus and Pomodoro events are private ([`EventKind::is_private`]): they
//! are shown on the Journey screen only.

pub mod attribute;
pub mod awards;
pub mod badges;
pub mod class;
pub mod engine;
pub mod event;
pub mod forest;
pub mod history;
pub mod level;
pub mod metric;
pub mod pomodoro;
pub mod profile;
pub mod quests;
pub mod rhythm;
pub mod state;
pub mod tally;
pub mod trophies;
pub mod xp;

#[cfg(test)]
mod tests;

pub use attribute::{Attribute, AttributeScores};
pub use awards::{Award, AwardBook};
pub use badges::{Badge, Family, Tier};
pub use class::{suggested_class, title_rank, JourneyClass};
pub use engine::{Gains, Journey, Today};
pub use event::{EventKey, EventKind, JourneyEvent};
pub use level::{level_of, xp_for_level, LevelProgress};
pub use metric::Metric;
pub use profile::JourneyProfile;
pub use rhythm::Rhythm;
pub use state::JourneyState;
pub use tally::Tally;
pub use trophies::Trophy;
