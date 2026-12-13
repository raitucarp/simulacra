//! The `threads` set: the demo with one long conversation (P19): twenty replies by three agents
//! and two people, five levels deep, its first post linked from one post, quoted by another and
//! used as the `source` property of a third, for the pictures of the threads guide.

use super::posts::{publish, PostRow};
use super::records::Sheet;
use crate::error::Result;
use crate::state::AppState;
use jiff::Timestamp;

const THREADS: &str = include_str!("../../../assets/fixtures/demo_threads.json");

/// The first post of the conversation (the set's test reads it).
#[cfg(test)]
pub const ROOT: &str = "demo_t01";

/// Publishes the conversation and the posts pointing at it.
pub(super) fn add(state: &mut AppState, now: Timestamp) -> Result<()> {
    publish(state, Sheet::read(THREADS, now)?.rows::<PostRow>("posts")?)
}
