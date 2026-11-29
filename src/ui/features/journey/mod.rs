//! The Journey screen (WS4) and its small companions:
//!
//! - Character: portrait, class, level ring, experience bar, attribute radar and rhythm.
//! - Quests: the story as a branching map, the day's and the week's quests, the quest log.
//! - Cabinet: badges and trophies, the locked ones as silhouettes with a hint.
//! - Pomodoro: the focus cycle ([`PomodoroClock`], also shown in the title bar).
//! - Forest: a tree for every completed Pomodoro.
//!
//! [`JourneyPanel`] is the page entity; the shell owns the journey ([`JourneyData`]) and
//! applies its [`JourneyAction`]s. [`widget`] is the right-sidebar card (nothing private on
//! it), [`celebration`] the card and particles of a level or an award.

pub mod celebration;
pub mod clock;
pub mod data;
pub mod events;
mod panel;
mod render;
pub mod tab;
pub mod text;
pub mod widget;

#[cfg(test)]
mod tests;

pub use clock::{ClockEvent, PomodoroClock};
pub use data::JourneyData;
pub use events::JourneyAction;
pub use panel::JourneyPanel;
pub use tab::JourneyTab;
