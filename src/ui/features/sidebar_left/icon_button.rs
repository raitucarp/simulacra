//! A square icon-only button that runs a command, named for screen readers, with a tooltip
//! naming it and its shortcut on hover, and its name under it on keyboard focus.

use super::tooltip::with_tooltip;
use super::SidebarCallbacks;
use crate::theme::ThemeTokens;
use crate::ui::features::command_palette::CommandId;
use crate::ui::components::{focus_tip, FocusTip, KeyboardStop};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;
use std::rc::Rc;

pub(super) fn render_icon_button(
    id: &'static str,
    icon: LucideIcon,
    label: String,
    command: CommandId,
    callbacks: &SidebarCallbacks,
    theme: &ThemeTokens,
) -> FocusTip {
    let (hover_bg, hover_text) = (theme.hover_bg, theme.text_primary);
    let on_command = callbacks.on_command.clone();
    let button = div()
        .id(id)
        .size(theme.nav_rail_button_size)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(theme.radius_md)
        .cursor_pointer()
        .text_color(theme.text_muted)
        .hover(move |style| style.bg(hover_bg).text_color(hover_text))
        .pressable(theme, label.clone(), Rc::new(move |window, cx| on_command(command, window, cx)))
        .child(Icon::new(icon).size(theme.icon_size_sm));
    let button = with_tooltip(button, label.clone(), Some(command));
    focus_tip(id, label, move |handle| button.track_focus(handle).into_any_element())
}
