//! If-then posts: rules that do something with posts when something happens to posts. A
//! rule is itself a post (of the rule kind), so it is versioned, searchable and can be
//! quoted; it stays off the timeline. Everything here is pure:
//!
//! - [`spec`]: what a rule says (stored as its post's `kind_json`);
//! - [`event`]: what happened to a post, with the rule behind it, if any;
//! - [`facts`]: what conditions see of a post;
//! - [`evaluate`]: whether a rule runs for an event;
//! - [`timed`]: rules that wait (no reply, an age) or keep time;
//! - [`run`]: what each run did and how to take it back;
//! - [`recipes`]: ready-made rules; [`template`]: the words a rule writes.
//!
//! Safety: a rule never runs for its own change, chains stop after [`event::MAX_CHAIN`]
//! runs, each rule runs at most `limits.per_hour` times an hour, and a rule on every post
//! only waits on posts written after it.

pub mod evaluate;
pub mod event;
pub mod facts;
pub mod recipes;
pub mod run;
pub mod spec;
pub mod template;
pub mod timed;

#[cfg(test)]
mod tests;

pub use evaluate::Rule;
pub use event::{ActorKind, Happening, PostEvent, RuleCause, MAX_CHAIN};
pub use facts::{plain_tag, PostFacts};
pub use recipes::RecipeKey;
pub use template::title_of;
pub use run::{RuleRun, RunLog, UndoStep};
pub use spec::{Actor, Condition, KindIs, Repeat, RuleAction, RuleLimits, RuleScope, RuleSpec, Trigger};
