//! The compact identity card: avatar, name and handle (opens the Persona Lab) and a button
//! that opens the persona menu (U-60: every persona with the current one ticked). Both are tab
//! stops pressed by click, Enter or Space; the avatar shows the profile's hover card, and a
//! name too long for the sidebar shows whole on hover.

use crate::ui::components::{profile_avatar, truncated, DevId, KeyboardStop, NamedButton};
use crate::ui::features::popovers::persona::{with_persona_menu, PersonaChoices};
use crate::ui::dev_ids;
use crate::domain::{Profile, ProfileRole};
use crate::theme::ThemeTokens;
use crate::ui::atoms::render_avatar;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// Avatar initial shown when no profile is active.
const UNKNOWN_INITIAL: &str = "?";
const CARD_ID: &str = dev_ids::SIDEBAR_USER_CARD;
const OPEN_PERSONA_LAB_ID: &str = "sidebar-user-card-open-persona-lab";
const SWITCH_BUTTON_ID: &str = dev_ids::PERSONA_SWITCH;
const NAME_ID: &str = "sidebar-user-card-name";

/// The card; clicking the identity opens the Persona Lab, the switch button the persona menu.
pub fn render_interactive_user_card(
    profile: Option<&Profile>,
    theme: &ThemeTokens,
    on_open_persona_lab: impl Fn(&mut Window, &mut App) + 'static,
    personas: &PersonaChoices,
) -> impl IntoElement {
    div()
        .dev_id(CARD_ID)
        .w_full()
        .flex()
        .items_center()
        .gap(theme.spacing_2xs)
        .child(render_identity(profile, theme, on_open_persona_lab))
        .child(render_switch_button(personas))
}

fn render_identity(profile: Option<&Profile>, theme: &ThemeTokens, on_open_persona_lab: impl Fn(&mut Window, &mut App) + 'static) -> Stateful<Div> {
    let hover_bg = theme.hover_bg;
    let name = profile.map(|p| p.name.clone()).unwrap_or_else(|| t!("user.unknown").to_string());
    let handle = profile.map(Profile::display_handle).unwrap_or_default();
    let avatar = match profile {
        Some(profile) => profile_avatar("sidebar-user-card", profile, theme.avatar_size_sm, theme),
        None => render_avatar(UNKNOWN_INITIAL, &ProfileRole::UserPrimary, theme.avatar_size_sm, theme).into_any_element(),
    };
    let label = t!("a11y.open_persona_lab", name = name.as_str()).to_string();
    let text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(truncated(NAME_ID, name).text_size(theme.font_size_label).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary))
        .child(div().truncate().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(handle));
    div()
        .id(OPEN_PERSONA_LAB_ID)
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .p(theme.spacing_xs)
        .rounded(theme.radius_md)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_bg))
        .pressable(theme, label, Rc::new(on_open_persona_lab))
        .child(avatar)
        .child(text)
}

/// The button opening the persona menu above it; its name shows on hover.
fn render_switch_button(personas: &PersonaChoices) -> impl IntoElement {
    let button = Button::new(SWITCH_BUTTON_ID).ghost().small().icon(gpui_kit::component::Icon::new(LucideIcon::ChevronsUpDown)).named(t!("user.switch").to_string());
    with_persona_menu(button, Anchor::BottomRight, personas)
}
