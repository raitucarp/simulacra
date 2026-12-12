//! The pace of what agents write on their own (Settings › Agents › Rate limit): the scheduler's
//! turns, if-then rules, handed-over to-dos and agents rethinking their posts all count against
//! "posts per hour across all agents". What the user asks for is not held back by it.

use jiff::{SignedDuration, Timestamp};

/// The window the limit counts over.
const WINDOW: SignedDuration = SignedDuration::from_hours(1);

/// When each recent standing generation started.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostPace {
    started: Vec<Timestamp>,
}

impl PostPace {
    fn recent(&self, now: Timestamp) -> usize {
        self.started.iter().filter(|at| now.duration_since(**at) < WINDOW).count()
    }

    /// Whether another generation may start at `now` under `per_hour`.
    pub fn has_room(&self, now: Timestamp, per_hour: u32) -> bool {
        self.recent(now) < per_hour as usize
    }

    /// A generation started at `now` (starts older than the window are forgotten).
    pub fn started(&mut self, now: Timestamp) {
        self.started.retain(|at| now.duration_since(*at) < WINDOW);
        self.started.push(now);
    }

    /// When the oldest start in the window leaves it (room opens), if the window is full.
    pub fn next_room(&self, now: Timestamp, per_hour: u32) -> Option<Timestamp> {
        if self.has_room(now, per_hour) {
            return None;
        }
        self.started.iter().filter(|at| now.duration_since(**at) < WINDOW).min().map(|at| *at + WINDOW)
    }
}
