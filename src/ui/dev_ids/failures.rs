//! Failed model calls (U-13): the failed-run rows in the stream and the Last AI error row in
//! Settings › AI & Models; see the parent module for the rules.

/// A failed run's row `failed-run:<id>`, and its buttons `failed-run-retry-<id>`,
/// `failed-run-settings-<id>` and `failed-run-dismiss-<id>`.
pub const FAILED_RUN: &str = "failed-run";
pub const FAILED_RUN_RETRY: &str = "failed-run-retry";
pub const FAILED_RUN_SETTINGS: &str = "failed-run-settings";
pub const FAILED_RUN_DISMISS: &str = "failed-run-dismiss";
/// The Last AI error row in Settings › AI & Models, and its Copy button.
pub const LAST_AI_ERROR: &str = "last-ai-error";
pub const LAST_AI_ERROR_COPY: &str = "last-ai-error-copy";

/// Every id above (chained to the catalogue by the capture targets).
pub const FAILURE_IDS: &[&str] = &[FAILED_RUN, FAILED_RUN_RETRY, FAILED_RUN_SETTINGS, FAILED_RUN_DISMISS, LAST_AI_ERROR, LAST_AI_ERROR_COPY];
