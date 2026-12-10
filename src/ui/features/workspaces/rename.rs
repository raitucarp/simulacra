//! The small dialog that renames a workspace, under the title bar over a scrim. Enter saves,
//! Escape or a click outside cancels; an empty name gives the built-in name back.

use super::{WorkspaceAction, WorkspaceHandler};
use crate::theme::ThemeTokens;
use crate::ui::atoms::ElevationExt;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use crate::ui::feedback::ScrimExt;
use gpui_kit::*;
use rust_i18n::t;

const ESCAPE_KEY: &str = "escape";
const SCRIM_ID: &str = "workspace-rename-scrim";

/// A button sending `action`.
fn button(id: &'static str, label_key: &str, action: WorkspaceAction, on: &WorkspaceHandler) -> Button {
    let on = on.clone();
    Button::new(id).label(t!(label_key).to_string()).on_click(move |_, window, cx| on(action.clone(), window, cx))
}

/// Cancel and Save, at the end of the dialog.
fn actions(on: &WorkspaceHandler, theme: &ThemeTokens) -> Div {
    div()
        .flex()
        .justify_end()
        .gap(theme.control_gap)
        .child(button(dev_ids::WORKSPACE_RENAME_CANCEL, "workspaces.rename.cancel", WorkspaceAction::RenameCancel, on).ghost())
        .child(button(dev_ids::WORKSPACE_RENAME_SAVE, "workspaces.rename.save", WorkspaceAction::RenameSave, on).primary())
}

/// The dialog over the whole window, editing `input`.
pub fn render_rename(input: &Entity<InputState>, on: &WorkspaceHandler, theme: &ThemeTokens) -> Stateful<Div> {
    let (dismiss, escape) = (on.clone(), on.clone());
    let actions = actions(on, theme);
    let card = div()
        .dev_id(dev_ids::WORKSPACE_RENAME)
        .w(theme.workspace_rename_width)
        .mt(theme.titlebar_height)
        .flex()
        .flex_col()
        .gap(theme.stack_gap)
        .p(theme.card_padding)
        .rounded(theme.radius_lg)
        .border(theme.border_width_hairline)
        .border_color(theme.border)
        .bg(theme.bg_elevated)
        .elevation_shadow(theme)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.key == ESCAPE_KEY {
                escape(WorkspaceAction::RenameCancel, window, cx);
            }
        })
        .child(div().text_size(theme.font_size_md).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("workspaces.rename.title").to_string()))
        .child(Input::new(input))
        .child(actions);
    div()
        .id(SCRIM_ID)
        .absolute()
        .inset_0()
        .occlude()
        .bg(theme.bg_scrim)
        .flex()
        .justify_center()
        .items_start()
        .dismiss_on_click(false, move |window, cx| dismiss(WorkspaceAction::RenameCancel, window, cx))
        .child(card)
}
