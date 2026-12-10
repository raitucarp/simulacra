//! Live syntax while composing, the way X and Threads do it:
//!
//! - [`trigger_at`]: the `@mention`, `#hashtag` or `[[link` being typed at the caret, which the
//!   suggestion popover completes;
//! - [`settled_spans`]: the finished ones, drawn as live tokens while the rest is still typed;
//! - [`rank`]: what the popover offers for the query typed so far.

mod rank;
mod spans;
mod trigger;
#[cfg(test)]
mod tests;

pub use rank::{rank, Candidate, MAX_CANDIDATES};
pub use spans::{live_spans, settled_spans, LiveSpan};
pub use trigger::{completion, trigger_at, Trigger, TriggerKind};
