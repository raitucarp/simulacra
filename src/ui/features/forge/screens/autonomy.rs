//! Review and the celebration promise an agent that reads, replies and posts; while
//! autonomous posting is off they say so, with a button that turns it on in place.

use crate::state::forge::ForgeKind;
use crate::ui::components::autonomy_off_notice;
use crate::ui::features::forge::view::{ForgeEvent, ForgeHandle, ForgeView};
use gpui_kit::*;

impl ForgeView {
    /// The "Autonomous posting is off" notice, for an agent while the switch is off.
    pub(super) fn autonomy_notice(&self, handle: &ForgeHandle) -> Option<Div> {
        if self.context.autonomy || self.draft.kind() != ForgeKind::Agent {
            return None;
        }
        let turn_on = handle.act(|_, _, cx| cx.emit(ForgeEvent::EnableAutonomy));
        Some(autonomy_off_notice(&self.theme, move |window, cx| turn_on(window, cx)))
    }

    /// Follows the autonomous-posting switch.
    pub fn set_autonomy(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.context.autonomy != on {
            self.context.autonomy = on;
            cx.notify();
        }
    }
}
