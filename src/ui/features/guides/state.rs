//! [`GuideState`]: which guide cards were dismissed, and the one asked for again.

use super::screen::GuideScreen;
use std::collections::BTreeSet;

/// The cards' state, remembered as the keys of the dismissed ones.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuideState {
    /// Keys of the dismissed screens (one of another version is kept as it is).
    dismissed: BTreeSet<String>,
    /// Shown because the user asked for it (Help), even if dismissed or switched off.
    asked: Option<GuideScreen>,
}

impl GuideState {
    /// The state remembered as `keys`.
    pub fn new(keys: BTreeSet<String>) -> Self {
        Self { dismissed: keys, asked: None }
    }

    /// Whether the card of `screen` shows (`enabled`: guides are on in the settings).
    pub fn shows(&self, screen: GuideScreen, enabled: bool) -> bool {
        self.asked == Some(screen) || (enabled && !self.dismissed.contains(screen.key()))
    }

    /// Puts the card of `screen` away for good; the keys to remember.
    pub fn dismiss(&mut self, screen: GuideScreen) -> &BTreeSet<String> {
        self.asked = self.asked.filter(|asked| *asked != screen);
        self.dismissed.insert(screen.key().to_string());
        &self.dismissed
    }

    /// Shows the card of `screen` now.
    pub fn ask(&mut self, screen: GuideScreen) {
        self.asked = Some(screen);
    }

    /// Every card shows again; the (empty) keys to remember.
    pub fn reset(&mut self) -> &BTreeSet<String> {
        *self = Self::default();
        &self.dismissed
    }
}
