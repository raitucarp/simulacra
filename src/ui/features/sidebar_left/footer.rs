//! The footer: preferences (Settings, Appearance, Keyboard shortcuts) and the documentation
//! (P17) beside the identity card.
//! The rail stacks the same buttons and the avatar, then the expand button.

use crate::ui::dev_ids;
use super::header::render_collapse_toggle;
use super::icon_button::render_icon_button;
use super::user_card::render_interactive_user_card;
use super::SidebarCallbacks;
use crate::state::{AppState, NavigationTab};
use crate::theme::ThemeTokens;
use crate::ui::features::popovers::persona::{identity_button, with_persona_menu, PersonaChoices};
use crate::ui::features::command_palette::{spec, CommandId};
use crate::ui::components::KeyboardStop;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

const SETTINGS_ROW_ID: &str = dev_ids::SIDEBAR_SETTINGS;
const APPEARANCE_ID: &str = dev_ids::SIDEBAR_APPEARANCE;
const SHORTCUTS_ID: &str = dev_ids::SIDEBAR_SHORTCUTS;
const DOCS_ID: &str = dev_ids::SIDEBAR_DOCS; // P17: the docs as a place of the footer
const SETTINGS_ID: &str = "sidebar-footer-settings-icon";
const RAIL_AVATAR_ID: &str = dev_ids::SIDEBAR_RAIL_AVATAR;

pub(super) fn render_footer(state: &AppState, is_rail: bool, callbacks: &SidebarCallbacks, theme: &ThemeTokens) -> Div {
    let footer = div().flex().flex_col().gap(theme.spacing_2xs).pt(theme.spacing_xs).border_t(theme.border_width_hairline).border_color(theme.border_subtle);
    let appearance = render_icon_button(APPEARANCE_ID, LucideIcon::Palette, spec(CommandId::OpenAppearance).title(), CommandId::OpenAppearance, callbacks, theme);
    let shortcuts = render_icon_button(SHORTCUTS_ID, LucideIcon::Keyboard, spec(CommandId::ShowShortcuts).title(), CommandId::ShowShortcuts, callbacks, theme);
    let docs = render_icon_button(DOCS_ID, LucideIcon::BookOpenText, spec(CommandId::OpenDocs).title(), CommandId::OpenDocs, callbacks, theme);
    if is_rail {
        let settings = render_icon_button(SETTINGS_ID, LucideIcon::Settings, spec(CommandId::OpenSettings).title(), CommandId::OpenSettings, callbacks, theme);
        return footer
            .items_center()
            .child(settings)
            .child(appearance)
            .child(shortcuts)
            .child(docs)
            .child(render_rail_avatar(state, callbacks, theme))
            .child(render_collapse_toggle(true, callbacks, theme));
    }
    let nav = callbacks.on_select_nav.clone();
    let preferences = div().flex().items_center().gap(theme.spacing_2xs).child(render_settings_row(callbacks, theme)).child(appearance).child(shortcuts).child(docs);
    footer.child(preferences).child(render_interactive_user_card(
        state.current_profile(),
        theme,
        move |window, cx| nav(NavigationTab::PersonaLab, window, cx),
        &persona_choices(state, callbacks),
    ))
}

/// "Settings" with its icon, filling the row beside the icon buttons.
fn render_settings_row(callbacks: &SidebarCallbacks, theme: &ThemeTokens) -> Stateful<Div> {
    let (hover_bg, on_click) = (theme.hover_bg, callbacks.on_command.clone());
    let on_key = on_click.clone();
    div()
        .id(SETTINGS_ROW_ID)
        .flex_1()
        .min_w_0()
        .h(theme.nav_row_height)
        .px(theme.spacing_sm)
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .rounded(theme.radius_md)
        .cursor_pointer()
        .text_color(theme.text_secondary)
        .hover(move |style| style.bg(hover_bg))
        .keyboard_stop(theme, Rc::new(move |window, cx| on_key(CommandId::OpenSettings, window, cx)))
        .on_click(move |_, window, cx| on_click(CommandId::OpenSettings, window, cx))
        .child(div().w(theme.nav_icon_slot_width).flex().justify_center().text_color(theme.text_muted).child(Icon::new(LucideIcon::Settings).size(theme.icon_size_sm)))
        .child(div().flex_1().min_w_0().truncate().text_size(theme.font_size_label).child(t!("sidebar.settings").to_string()))
}

/// The persona menu of `state`, its picks sent through `callbacks` (U-60).
fn persona_choices(state: &AppState, callbacks: &SidebarCallbacks) -> PersonaChoices {
    PersonaChoices::of(state, callbacks.on_persona.clone())
}

/// The active persona's avatar; opens the persona menu (U-60: the rail can switch too).
fn render_rail_avatar(state: &AppState, callbacks: &SidebarCallbacks, theme: &ThemeTokens) -> impl IntoElement {
    with_persona_menu(identity_button(RAIL_AVATAR_ID, state.current_profile(), true, theme), Anchor::BottomLeft, &persona_choices(state, callbacks))
}
