//! The sets made for one guide each: the demo with more of what that guide shows.

use super::{alchemy, canvas, frames, publications, rules, threads};
use crate::error::Result;
use crate::state::AppState;
use jiff::Timestamp;

/// The sets built on top of the demo.
pub(super) const GUIDES: &[&str] = &["rules", "canvas", "alchemy", "frames", "publications", "threads"];

/// Adds what the guide set `name` shows to the demo already in `state`.
pub(super) fn extend(name: &str, state: &mut AppState, now: Timestamp) -> Result<()> {
    match name {
        "rules" => rules::add(state, now),
        "canvas" => canvas::extend(state),
        "alchemy" => {
            canvas::extend(state)?;
            alchemy::add(state, now)
        }
        "frames" => frames::add(state, now),
        "publications" => publications::add(state, now),
        "threads" => threads::add(state, now),
        _ => Ok(()),
    }
}
