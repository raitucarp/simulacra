//! An `@handle` in a post: the profile's link colour, its card on hover and the profile on a
//! click, like the author's own avatar and name. A handle that names no profile stays text.

use super::inline::{body_text, with_trailing};
use super::super::lookup::PostLookup;
use super::BodyLinks;
use crate::theme::ThemeTokens;
use crate::ui::components::profile_link;
use gpui_kit::{AnyElement, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled};

/// The `index`-th item of the body, the mention `handle`, with its trailing punctuation.
pub(super) fn mention<L: PostLookup>(index: usize, handle: &str, trailing: &str, lookup: &L, theme: &ThemeTokens, links: &BodyLinks) -> AnyElement {
    let Some(profile) = lookup.profile_by_handle(handle) else {
        return body_text(theme).child(format!("{handle}{trailing}")).into_any_element();
    };
    let hover_bg = theme.hover_bg;
    let span = body_text(theme)
        .px(theme.spacing_3xs)
        .rounded(theme.radius_xs)
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.accent_agent_text)
        .hover(move |style| style.bg(hover_bg))
        .child(handle.to_string());
    let scope = format_args!("mention-{}-{index}", links.scope);
    with_trailing(profile_link(scope, profile, span, theme), trailing, theme)
}
