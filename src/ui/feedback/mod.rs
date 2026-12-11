//! Feedback primitives (U-41, U-29, U-43): how the app tells the user something happened and
//! how a sheet holding their input may close.
//!
//! - [`show`]: every toast goes through it, so Settings › Notifications decides what shows.
//! - [`failure`]: a failed action, shown even with toasts off and kept until closed.
//! - [`undo_toast`]: the shared Undo toast, at least ten seconds, held while pointed at.
//! - [`request_dismiss`] and [`ScrimExt`]: guarded dismiss for sheets with unsaved input.

mod guard;
mod toast;
mod undo;

pub(crate) use guard::{request_dismiss, DiscardPrompt, DismissFn, ScrimExt};
pub(crate) use toast::{alert, failure, set_toast_prefs, show};
pub(crate) use undo::{undo_toast, ToastLink, UndoToast};
