//! Icon-only buttons that say what they do (U-25, U-28): every one is named for screen
//! readers, shows its name as a tooltip, and is at least 24 px square.

use super::focus_tip::{focus_tip, FocusTip};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

/// A ghost icon button named `label`: the accessible name, the hover tooltip and a 24 px square
/// target (the kit's small size). Chain the variant, the click or a dropdown as usual.
pub fn icon_button(id: impl Into<ElementId>, icon: LucideIcon, label: impl Into<SharedString>) -> Button {
    Button::new(id).ghost().small().icon(Icon::new(icon)).named(label)
}

/// An [`icon_button`] whose name also shows while it has keyboard focus. `configure` adds the
/// click and anything else that keeps it a `Button`.
pub fn tipped_icon_button(id: impl Into<ElementId>, icon: LucideIcon, label: impl Into<SharedString>, configure: impl FnOnce(Button) -> Button) -> FocusTip {
    let (id, label) = (id.into(), label.into());
    let button = configure(icon_button(id.clone(), icon, label.clone()));
    focus_tip(id, label, move |handle| button.track_focus(handle).into_any_element())
}

/// Names a kit button that shows only an icon: `label` is both its hover tooltip and what screen
/// readers announce (the kit reads a button's label, never its tooltip, as its name).
pub trait NamedButton {
    fn named(self, label: impl Into<SharedString>) -> Self;
}

impl NamedButton for Button {
    fn named(self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.tooltip(label.clone()).accessibility_label(label)
    }
}
