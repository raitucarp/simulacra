//! XP rules. Every kind has a base; focus time earns by its minutes and a quest by its
//! reward. The first [`FULL_PER_DAY`] events of a kind on a day earn in full and the rest
//! half, so a long day still counts and nobody needs to grind. Nothing ever takes XP away.

use super::event::{EventKind, JourneyEvent};
use jiff::civil::Date;
use std::collections::HashMap;

/// Events of one kind on one day that earn their full XP.
pub const FULL_PER_DAY: u32 = 12;
/// Minutes of focus per XP, and the most one session earns.
const MINUTES_PER_XP: u32 = 2;
const MAX_FOCUS_XP: u32 = 90;
/// A Pomodoro earns a little more than plain focus: it was finished as planned.
const POMODORO_BONUS: u32 = 8;
/// XP of one garden stage.
const GARDEN_XP: u32 = 15;
const HALF: u32 = 2;

/// XP of one event before the daily taper.
pub fn base_xp(event: &JourneyEvent) -> u32 {
    match event.kind {
        EventKind::Post => 10,
        EventKind::Reply => 8,
        EventKind::Journal | EventKind::Import => 15,
        EventKind::Review => 12,
        EventKind::Card => 6,
        EventKind::Focus => focus_xp(event.amount),
        EventKind::Pomodoro => focus_xp(event.amount) + POMODORO_BONUS,
        EventKind::Belief | EventKind::Credence | EventKind::Answer | EventKind::Goal => 20,
        EventKind::Debate | EventKind::Experiment => 25,
        EventKind::Garden => GARDEN_XP * event.amount.max(1),
        EventKind::Task => 5,
        EventKind::Quest => event.amount,
    }
}

fn focus_xp(minutes: u32) -> u32 {
    (minutes / MINUTES_PER_XP).clamp(1, MAX_FOCUS_XP)
}

/// Counts the events of each kind and day, so the taper is the same in every fold.
#[derive(Debug, Default)]
pub struct Taper(HashMap<(Date, EventKind), u32>);

impl Taper {
    /// XP of `event`, the next of its kind on its day.
    pub fn xp(&mut self, event: &JourneyEvent) -> u32 {
        let base = base_xp(event);
        if !event.kind.is_activity() {
            return base;
        }
        let seen = self.0.entry((event.day, event.kind)).or_default();
        *seen += 1;
        if *seen > FULL_PER_DAY { base.div_ceil(HALF) } else { base }
    }
}
