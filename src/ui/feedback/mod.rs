//! Feedback primitives (U-41, U-29, U-43): how the app tells the user something happened and
//! how a sheet holding their input may close.
//!
//! - [`show`]: every toast goes through it, so Settings › Notifications decides what shows.
//! - [`failure`]: a failed action, shown even with toasts off and kept until closed.
//! - [`undo_toast`]: the shared Undo toast, at least ten seconds, held while pointed at.
//! - [`job_pill`]: how far a background job is (backups, imports).
//! - [`reason_text`]: the plain reason of a failed model call (U-13).
//! - [`request_dismiss`] and [`ScrimExt`]: guarded dismiss for sheets with unsaved input.

mod ai_failure;
mod guard;
mod keep; // U-02: "Keep editing · Discard · Save draft"
mod progress; // U-12, U-10: the pill of a background job
mod toast;
mod undo;

pub(crate) use ai_failure::{fixed_in_settings, reason_text};
pub(crate) use guard::{request_dismiss, DiscardPrompt, DismissFn, ScrimExt};
pub(crate) use keep::{request_dismiss_or_keep, KeepChoice};
pub(crate) use progress::{job_pill, JobPill};
pub(crate) use toast::{alert, failure, set_toast_prefs, show};
pub(crate) use undo::{undo_toast, ToastLink, UndoToast};
