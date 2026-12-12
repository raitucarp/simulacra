//! The visual guides: the "How this works" card, the tour's buttons, the coach marks
//! (`coach-<key>`) and their popover.

pub const GUIDE_CARD: &str = "guide-card";
pub const GUIDE_GOT_IT: &str = "guide-got-it";
pub const GUIDE_CLOSE: &str = "guide-close";
pub const ONBOARDING_BACK: &str = "onboarding-back";
pub const ONBOARDING_NEXT: &str = "onboarding-next";
/// A progress dot, followed by its index: it opens that step.
pub const ONBOARDING_DOT: &str = "onboarding-dot";
pub const COACH_MARK: &str = "coach-";
pub const COACH_POPOVER: &str = "coach-popover";
pub const COACH_GOT_IT: &str = "coach-got-it";
/// The tour's "Connect a model" step: "Choose a model and key", "Test connection" and the
/// autonomous-posting switch (P13).
pub const ONBOARDING_CONNECT_SETUP: &str = "onboarding-connect-setup";
pub const ONBOARDING_CONNECT_TEST: &str = "onboarding-connect-test";
pub const ONBOARDING_CONNECT_AUTONOMY: &str = "onboarding-connect-autonomy";
