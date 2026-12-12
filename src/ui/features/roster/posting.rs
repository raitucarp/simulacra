//! P13 (U-22): an agent's "Posts on their own" switch, on its profile card and as a ticked
//! entry of its row's menu, so quieting one noisy agent no longer means step 10 of the Forge.
//! It is the same setting as the Forge's Daily life step, stored on the agent.

use super::params::PostingCallback;
use crate::domain::Profile;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{MenuItem, MenuText};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;

const LABEL_KEY: &str = "forge.field.is_active";

/// The switch and what its state means, for an agent's profile card.
pub(super) fn posting_switch(profile: &Profile, set: &PostingCallback, theme: &ThemeTokens) -> Div {
    let (id, on, set) = (profile.id.clone(), profile.config.is_active, set.clone());
    let switch = Switch::new(dev_ids::ROSTER_POSTS_ALONE).checked(on).small().label(t!(LABEL_KEY).to_string()).on_click(move |value, window, cx| set((id.clone(), *value), window, cx));
    let hint = if on { "roster.posting_on" } else { "roster.posting_off" };
    div().flex().flex_col().gap(theme.spacing_2xs).child(switch).child(div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(t!(hint).to_string()))
}

/// The ticked "Posts on their own" entry of an agent's row menu.
pub(super) fn posting_item(profile: &Profile, set: &PostingCallback) -> MenuItem {
    let (id, on, set) = (profile.id.clone(), profile.config.is_active, set.clone());
    MenuItem::new("roster.posts_alone", MenuText::key(LABEL_KEY)).icon(LucideIcon::Activity).checked(on).on_click(move |window, cx| set((id.clone(), !on), window, cx))
}
