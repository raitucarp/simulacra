//! The action slot of an illustrated state (P18, U-47): a primary button and an optional
//! secondary one under the hint, so an empty view offers its next step instead of only
//! describing it. Both are kit buttons, so Tab reaches them and Enter presses them.

use super::keyboard_stop::Activate;
use crate::theme::ThemeTokens;
use crate::ui::features::command_palette::CommandId;
use crate::ui::icons::LucideIcon;
use crate::ui::keymap::RunCommand;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use std::rc::Rc;

/// One button of an illustrated state.
#[derive(Clone)]
pub struct ArtAction {
    /// Its developer API id (`dev_ids`).
    pub id: &'static str,
    pub icon: LucideIcon,
    pub label: String,
    pub run: Activate,
}

impl ArtAction {
    /// A button that runs `run`.
    pub fn new(id: &'static str, icon: LucideIcon, label: impl Into<String>, run: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self { id, icon, label: label.into(), run: Rc::new(run) }
    }

    /// A button that runs the registry `command`, as its shortcut or the palette would.
    pub fn command(id: &'static str, icon: LucideIcon, label: impl Into<String>, command: CommandId) -> Self {
        Self::new(id, icon, label, move |window, cx| window.dispatch_action(Box::new(RunCommand(command)), cx))
    }

    /// The action as a small kit button, without a variant (callers pick primary or outline).
    pub fn button(self) -> Button {
        let run = self.run;
        Button::new(self.id).small().icon(Icon::new(self.icon)).label(self.label).on_click(move |_, window, cx| {
            cx.stop_propagation();
            run(window, cx);
        })
    }
}

/// The buttons in a centred row: the primary filled, the secondary outlined (`None`: no buttons).
pub(super) fn action_row(primary: Option<ArtAction>, secondary: Option<ArtAction>, theme: &ThemeTokens) -> Option<Div> {
    if primary.is_none() && secondary.is_none() {
        return None;
    }
    let primary = primary.map(|action| action.button().primary());
    let secondary = secondary.map(|action| action.button().outline());
    Some(div().flex().flex_wrap().justify_center().gap(theme.control_gap).children(primary).children(secondary))
}
