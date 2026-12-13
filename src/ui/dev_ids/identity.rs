//! Who the user is and writes as (U-59, U-60): the persona menu's triggers, the composer's
//! identity chip and the "What should we call you?" fields.

/// The sidebar card's button opening the persona menu.
pub const PERSONA_SWITCH: &str = "sidebar-user-card-switch-btn";
/// The composer's identity chip, beside the post button.
pub const COMPOSER_IDENTITY: &str = "composer-identity";
/// The tour's name step: the name and handle fields.
pub const ONBOARDING_NAME: &str = "onboarding-name";
pub const ONBOARDING_HANDLE: &str = "onboarding-handle";

/// Every id above (chained to the catalogue by the capture targets).
pub const IDENTITY_IDS: &[&str] = &[PERSONA_SWITCH, COMPOSER_IDENTITY, ONBOARDING_NAME, ONBOARDING_HANDLE];
