//! P17 (U-45): the title bar's Back and Forward arrows, beside the sidebar toggle. An arrow
//! with nowhere to go is greyed out; each names its shortcut.

use super::TitleBarAction;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::features::command_palette::CommandId;
use crate::ui::features::history::history_tooltip;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::base::Disableable;
use gpui_kit::component::Icon;
use gpui_kit::*;

/// What each arrow does; `None` while there is nowhere to go that way.
pub struct HistoryButtons {
    pub back: Option<TitleBarAction>,
    pub forward: Option<TitleBarAction>,
}

/// The two arrows.
pub(super) fn render_history_buttons(buttons: HistoryButtons, theme: &ThemeTokens) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(theme.spacing_2xs)
        .child(arrow(dev_ids::TITLE_BAR_BACK, LucideIcon::ArrowLeft, CommandId::GoBack, buttons.back))
        .child(arrow(dev_ids::TITLE_BAR_FORWARD, LucideIcon::ArrowRight, CommandId::GoForward, buttons.forward))
}

fn arrow(id: &'static str, icon: LucideIcon, command: CommandId, action: Option<TitleBarAction>) -> Button {
    use crate::ui::components::NamedButton;
    let button = Button::new(id).ghost().compact().icon(Icon::new(icon)).named(history_tooltip(command)).disabled(action.is_none());
    match action {
        Some(action) => button.on_click(move |_, window, cx| action(window, cx)),
        None => button,
    }
}
