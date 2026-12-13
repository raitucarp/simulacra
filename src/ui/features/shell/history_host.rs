//! P17 (U-45): what the shell remembers of where the user has been this session: the places
//! for Back and Forward, how far each thread was read, how the next place arrives, and the
//! "Moved to …" pill. All in memory; switching network forgets it.

use crate::domain::NetworkId;
use crate::ui::features::history::{Arrival, Jump, PlaceHistory, ThreadScroll};

/// How long the "Moved to …" pill stays.
pub const JUMP_PILL_MILLIS: u64 = 2400;

/// The shell's history.
#[derive(Default)]
pub struct HistoryHost {
    pub places: PlaceHistory,
    pub threads: ThreadScroll,
    /// How the next new place arrives (a search result, a step through the posts); taken by
    /// the next frame.
    pub arrival: Option<Arrival>,
    /// The "Moved to …" pill, while it shows.
    pub jump: Option<Jump>,
    /// Counts jumps, so a pill outlives only its own timer.
    pub jumps: u64,
    /// The network the places are in.
    pub network: Option<NetworkId>,
}

impl HistoryHost {
    /// Forgets every place and thread once the network changed (however it changed: the
    /// switcher, a new network): another network's posts are not this one's.
    pub fn follow_network(&mut self, network: &NetworkId) {
        if self.network.as_ref() == Some(network) {
            return;
        }
        self.network = Some(network.clone());
        self.places.clear();
        self.threads.clear();
        self.arrival = None;
    }
}
