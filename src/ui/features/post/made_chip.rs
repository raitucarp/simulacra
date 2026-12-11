//! U-15: the chip under a post of the user's whose text AI wrote (an Alchemy output, an Arena
//! verdict or summary, a Text studio rewrite), so it never passes for the user's own writing in
//! the feed. A graph's output with no AI in it says Alchemy wrote it. Pressing the chip opens
//! the post in the inspector, where "Behind this post" says the rest.

use super::controls::PostCardHandlers;
use super::lookup::PostLookup;
use super::made_text::made_chip_text;
use crate::domain::{Post, ProfileId};
use crate::theme::ThemeTokens;
use crate::ui::components::{observed, KeyboardStop};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::{div, AnyElement, Div, InteractiveElement, IntoElement, ParentElement, Styled};

/// The chip of `post`, or `None` when AI had no hand in it (or its author is an agent).
pub(super) fn made_chip<L: PostLookup>(post: &Post, lookup: &L, theme: &ThemeTokens, handlers: &PostCardHandlers) -> Option<Div> {
    let name_of = |id: &ProfileId| lookup.store().and_then(|state| state.user_profiles.iter().find(|profile| &profile.id == id)).map(|profile| profile.name.clone());
    let text = made_chip_text(post, lookup.author_of(post), &name_of)?;
    Some(div().flex().child(chip(post, text, theme, handlers)))
}

fn chip(post: &Post, text: String, theme: &ThemeTokens, handlers: &PostCardHandlers) -> AnyElement {
    let ai = post.extras.made.is_some();
    let (icon, color, edge) = if ai { (LucideIcon::Sparkles, theme.accent_agent_text, theme.accent_agent) } else { (LucideIcon::FlaskConical, theme.text_secondary, theme.border_subtle) };
    let chip = div()
        .id(dev_ids::item(dev_ids::POST_MADE_WITH, post.id.as_str()))
        .flex()
        .items_center()
        .gap(theme.spacing_2xs)
        .px(theme.spacing_xs)
        .py(theme.spacing_3xs)
        .rounded(theme.radius_full)
        .border(theme.border_width_hairline)
        .border_color(edge)
        .bg(theme.hover_bg)
        .cursor_pointer()
        .text_size(theme.font_size_xs)
        .font_weight(gpui_kit::FontWeight::MEDIUM)
        .text_color(color)
        .child(Icon::new(icon).size(theme.icon_size_xs))
        .child(text.clone())
        .pressable(theme, text, handlers.on_select.clone());
    observed(chip).into_any_element()
}
