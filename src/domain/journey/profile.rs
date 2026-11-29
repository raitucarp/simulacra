//! What Journey remembers besides its events: when the history was read in, when progress
//! was last reset (older history is not read again), and what was already celebrated.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// The single row of `journey_profile`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct JourneyProfile {
    /// When the one-time backfill ran.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backfilled_at: Option<Timestamp>,
    /// "Reset progress": events before it are never read in again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_at: Option<Timestamp>,
    /// The highest level already celebrated.
    pub celebrated_level: u32,
}

impl JourneyProfile {
    /// Progress reset at `now`: nothing to read in from before.
    pub fn reset(now: Timestamp) -> Self {
        Self { backfilled_at: Some(now), reset_at: Some(now), celebrated_level: 0 }
    }

    /// Whether something at `at` still counts (it happened after the last reset).
    pub fn counts(&self, at: Timestamp) -> bool {
        self.reset_at.is_none_or(|reset| at >= reset)
    }
}
