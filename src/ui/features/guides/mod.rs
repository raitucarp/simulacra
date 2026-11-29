//! Visual guides: the app explained by pictures, in plain language, where it is used.
//!
//! - `screen`: [`GuideScreen`], the "How this works" guide of every main screen.
//! - `card`: [`GuideCard`], the dismissible card showing one.
//! - `coach`: [`CoachMark`], what the "?" marks next to key controls explain.
//! - `coach_button`: [`coach_mark`], the "?" and its popover.
//! - `art`: [`GuideArt`], the illustration of a guide.
//! - `state`: [`GuideState`], which cards are showing and which were dismissed.
//! - `visible`: whether guides show at all (Settings › Appearance › Guides).
//!
//! The onboarding tour (`features::onboarding`) is the third kind of guide.

mod art;
mod card;
mod coach;
mod coach_button;
mod screen;
mod state;
mod visible;

pub use art::GuideArt;
pub use card::{GuideAction, GuideCard};
pub use coach::CoachMark;
pub use coach_button::{coach_mark, CoachButton};
pub use screen::GuideScreen;
pub use state::GuideState;
pub use visible::{guides_visible, set_guides_visible};

/// Prefix of every guide text key.
const KEY_PREFIX: &str = "guides";

#[cfg(test)]
mod tests;
