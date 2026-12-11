//! Every way a profile is named says who it is: resting the pointer on its avatar, name, handle or
//! an @mention of it shows a card with the portrait, name, handle, role and a few words about the
//! profile, and a click opens the profile (an agent's or persona's lab) through [`OpenProfile`],
//! which the shell's root handles.

use crate::domain::{Profile, ProfileId};
use crate::theme::ThemeTokens;
use super::keyboard_stop::KeyboardStop;
use crate::ui::atoms::{render_profile_avatar, render_role_badge};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::hover_card::HoverCard;
use gpui_kit::component::Sizable;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// Lines of the profile's description the card shows before cutting it off.
const ABOUT_LINES: usize = 3;
const OPEN_KEY: &str = "profile_card.open";

/// Opens a profile from anywhere in the app; the shell's root handles it.
#[derive(Debug, Clone, PartialEq, Eq, Action)]
#[action(namespace = simulacra, no_json)]
pub struct OpenProfile(pub ProfileId);

/// Asks the window to open `id`.
fn open(id: &ProfileId, window: &mut Window, cx: &mut App) {
    window.dispatch_action(Box::new(OpenProfile(id.clone())), cx);
}

/// `profile`'s avatar at `size`, with its hover card and click. `scope` tells apart the places
/// one profile appears at once (a post id, a row index), since every card needs its own id. The
/// avatar stays out of the Tab order: the name beside it is the stop for that profile.
pub fn profile_avatar(scope: impl std::fmt::Display, profile: &Profile, size: Pixels, theme: &ThemeTokens) -> AnyElement {
    let trigger = div().flex_shrink_0().rounded(theme.radius_full).child(render_profile_avatar(profile, size, theme));
    link(format_args!("avatar-{scope}"), profile, trigger, false, theme)
}

/// `content` (a name, a handle, an @mention, an avatar) as a way into `profile`: resting the
/// pointer on it shows the profile's card, a click (or Enter / Space on its tab stop) opens the
/// profile. Every place a profile is named behaves the same, as on X or Threads. `scope` must be
/// unique in the window.
pub fn profile_link(scope: impl std::fmt::Display, profile: &Profile, content: Div, theme: &ThemeTokens) -> AnyElement {
    link(scope, profile, content, true, theme)
}

/// A profile's name or handle as a [`profile_link`], underlined on hover like a link.
pub fn profile_name_link(scope: impl std::fmt::Display, profile: &Profile, name: Div, theme: &ThemeTokens) -> AnyElement {
    profile_link(scope, profile, name.hover(|style| style.underline()), theme)
}

/// A profile named by its avatar and `name` together: one link, one tab stop and one hover card
/// (transcripts, verdicts and lists where a person is the subject of the row).
pub fn profile_ref(scope: impl std::fmt::Display, profile: &Profile, size: Pixels, name: Div, theme: &ThemeTokens) -> AnyElement {
    let content = div().min_w_0().flex().items_center().gap(theme.inline_gap).child(render_profile_avatar(profile, size, theme)).child(name.min_w_0().hover(|style| style.underline()));
    link(format_args!("ref-{scope}"), profile, content, true, theme)
}

/// The shared link: announced as a link named after the profile; `focusable` puts it in the Tab
/// order (assistive technology can always reach and press it).
fn link(scope: impl std::fmt::Display, profile: &Profile, content: Div, focusable: bool, theme: &ThemeTokens) -> AnyElement {
    let key = SharedString::from(format!("profile-{scope}-{}", profile.id));
    let id = profile.id.clone();
    let trigger = content
        .id(key.clone())
        .cursor_pointer()
        // The card under it would take the press as "select this post".
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .pressable(theme, spoken_name(profile), Rc::new(move |window, cx| open(&id, window, cx)))
        .role(Role::Link)
        .when(!focusable, |trigger| trigger.tab_stop(false));
    let (profile, theme) = (profile.clone(), theme.clone());
    HoverCard::new(key).anchor(Anchor::TopLeft).trigger(trigger).content(move |_, _, _| profile_card(&profile, &theme)).into_any_element()
}

/// "Occupation · place", when the profile has either.
fn subtitle(profile: &Profile) -> Option<String> {
    let persona = &profile.config;
    let parts: Vec<&str> = [persona.occupation.trim(), persona.location_culture.trim()].into_iter().filter(|part| !part.is_empty()).collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// A few words about the profile: its bio, else its description.
fn about(profile: &Profile) -> Option<String> {
    let persona = &profile.config;
    [persona.bio.trim(), persona.description.trim()].into_iter().find(|text| !text.is_empty()).map(str::to_string)
}

/// The card shown while the pointer rests on a profile's avatar, name, handle or mention.
fn profile_card(profile: &Profile, theme: &ThemeTokens) -> Div {
    let id = profile.id.clone();
    let name = div().min_w_0().truncate().font_family(theme.font_family_display.clone()).text_size(theme.font_size_base).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(profile.name.clone());
    let handle = div().min_w_0().truncate().text_size(theme.font_size_xs).text_color(theme.text_muted).child(profile.handle.clone());
    let identity = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_2xs).child(name).child(handle).child(div().flex().child(render_role_badge(&profile.role, theme)));
    let muted = |size: Pixels| div().min_w_0().text_size(size).text_color(theme.text_secondary);
    div()
        .w(theme.profile_card_width)
        .max_w_full()
        .p(theme.card_padding)
        .flex()
        .flex_col()
        .gap(theme.spacing_sm)
        .child(div().flex().items_center().gap(theme.spacing_sm).child(render_profile_avatar(profile, theme.avatar_size_lg, theme)).child(identity))
        .children(subtitle(profile).map(|text| muted(theme.font_size_xs).truncate().child(text)))
        .children(about(profile).map(|text| muted(theme.font_size_sm).line_height(relative(theme.line_height_body)).line_clamp(ABOUT_LINES).text_ellipsis().child(text)))
        .child(
            Button::new("profile-card-open")
                .label(t!(OPEN_KEY).to_string())
                .small()
                .primary()
                .on_click(move |_, window, cx| open(&id, window, cx)),
        )
}

/// What a screen reader says for a link to `profile`: an agent is named as AI (U-16).
fn spoken_name(profile: &Profile) -> String {
    if profile.is_agent() { t!("role.agent_link", name = profile.name.as_str()).to_string() } else { profile.name.clone() }
}
