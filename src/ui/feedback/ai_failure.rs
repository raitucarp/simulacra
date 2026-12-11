//! Plain words for a failed model call (U-13, U-14): the short reason a failed run, an
//! Alchemy node, a toast and Settings › AI & Models show, and whether Settings can fix it.

use crate::domain::post_actions::ActionFailureKind;
use rust_i18n::t;

/// The locale key of a run the worker could not start at all.
const WORKER_KEY: &str = "worker";

/// The short reason of a failure (`None`: the worker could not run it).
pub(crate) fn reason_text(cause: Option<ActionFailureKind>) -> String {
    let key = format!("ai_failure.reason.{}", cause.map_or(WORKER_KEY, ActionFailureKind::key));
    t!(key.as_str()).to_string()
}

/// Whether the fix is in Settings › AI & Models (a missing or refused key, a wrong model).
pub(crate) fn fixed_in_settings(cause: Option<ActionFailureKind>) -> bool {
    matches!(cause, Some(ActionFailureKind::NoKey | ActionFailureKind::Rejected))
}

#[cfg(test)]
mod tests {
    use super::{fixed_in_settings, reason_text};
    use crate::domain::post_actions::ActionFailureKind;

    #[test]
    fn every_cause_has_plain_words() {
        for cause in ActionFailureKind::ALL.iter().copied().map(Some).chain([None]) {
            assert!(!reason_text(cause).starts_with("ai_failure."), "{cause:?}");
        }
        assert!(fixed_in_settings(Some(ActionFailureKind::NoKey)) && !fixed_in_settings(Some(ActionFailureKind::Network)));
    }
}
