//! What the shell keeps for "Ask before spending" (sb P16): this session's consent, whether a
//! confirm is on screen, the window the confirm opens in, and what was spent by whom (P12).

use crate::domain::spend::{SpendConsent, UsageLedger};
use gpui_kit::AnyWindowHandle;

/// The consent of the window's session.
pub struct SpendHost {
    pub consent: SpendConsent,
    /// A confirm is open (a second action waits for it instead of opening another).
    pub asking: bool,
    pub window: AnyWindowHandle,
    /// This month's and recent spend, by day and source (loaded with the budget).
    pub ledger: UsageLedger,
}

impl SpendHost {
    pub(super) fn new(window: AnyWindowHandle) -> Self {
        Self { consent: SpendConsent::default(), asking: false, window, ledger: UsageLedger::default() }
    }
}
