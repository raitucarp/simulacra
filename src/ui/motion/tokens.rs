//! Motion tokens: how long things take and how they spring.

use gpui_kit::SpringConfig;
use std::time::Duration;

/// Longest common transition (celebrations may take longer).
pub const MAX_COMMON: Duration = Duration::from_millis(250);
/// List items after this many enter together with it.
pub const MAX_STAGGERED: usize = 6;
/// Delay between two items of a staggered list.
const STAGGER_STEP: Duration = Duration::from_millis(18);

/// How long an animation takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Speed {
    /// Feedback on the thing being pressed.
    Instant,
    /// Small things: a popover, a list item.
    Fast,
    /// Screens, dialogs and cards.
    Base,
    /// Large surfaces sliding in.
    Slow,
    /// Something worth a moment: a finished goal, the end of the tour.
    Celebrate,
}

impl Speed {
    pub const ALL: [Self; 5] = [Self::Instant, Self::Fast, Self::Base, Self::Slow, Self::Celebrate];

    pub const fn duration(self) -> Duration {
        Duration::from_millis(match self {
            Self::Instant => 70,
            Self::Fast => 130,
            Self::Base => 180,
            Self::Slow => 240,
            Self::Celebrate => 700,
        })
    }
}

/// How a spring feels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Spring {
    /// Quick, without overshoot: hover lifts.
    Snappy,
    /// Calm, without overshoot: progress.
    Gentle,
    /// A little overshoot: celebrations.
    Bouncy,
}

impl Spring {
    pub const ALL: [Self; 3] = [Self::Snappy, Self::Gentle, Self::Bouncy];

    /// Stiffness, damping and mass.
    pub const fn config(self) -> SpringConfig {
        match self {
            Self::Snappy => SpringConfig::new(620.0, 50.0, 1.0),
            Self::Gentle => SpringConfig::new(210.0, 29.0, 1.0),
            Self::Bouncy => SpringConfig::new(320.0, 20.0, 1.0),
        }
    }
}

/// How long the item at `index` of a list waits before it enters.
pub fn stagger_delay(index: usize) -> Duration {
    STAGGER_STEP * index.min(MAX_STAGGERED) as u32
}
