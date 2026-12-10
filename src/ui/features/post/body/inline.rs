//! Inline pieces of the body flow: the prose text style, clickable links and trailing
//! punctuation kept with the element before it.

use super::super::lookup::PostLookup;
use super::OpenTextAction;
use crate::theme::ThemeTokens;
use crate::ui::atoms::{render_hashtag_span, render_obsidian_pill};
use gpui_kit::{div, relative, AnyElement, Div, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled};

/// Makes an inline link dispatch `action(value)` on press without selecting the card.
pub(super) fn clickable(element: impl IntoElement, value: &str, action: Option<&OpenTextAction>) -> AnyElement {
    let Some(action) = action.cloned() else {
        return element.into_any_element();
    };
    let value = value.to_string();
    div()
        .child(element)
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            action(value.clone(), window, cx);
        })
        .into_any_element()
}

/// Base body prose text style.
pub(super) fn body_text(theme: &ThemeTokens) -> Div {
    div()
        .font_family(theme.font_family_body.clone())
        .text_size(theme.font_size_md)
        .text_color(theme.text_primary)
        .line_height(relative(theme.line_height_body))
}

/// Wraps an inline element with its trailing punctuation so they never wrap apart.
pub(super) fn with_trailing(element: AnyElement, trailing: &str, theme: &ThemeTokens) -> AnyElement {
    if trailing.is_empty() {
        return element;
    }
    div()
        .flex()
        .items_center()
        .gap_0()
        .child(element)
        .child(body_text(theme).child(trailing.to_string()))
        .into_any_element()
}

/// A `#tag` in the line: clickable only when the body has a tag handler.
pub(super) fn hashtag(tag: &str, trailing: &str, theme: &ThemeTokens, links: &super::BodyLinks) -> AnyElement {
    let span = render_hashtag_span(tag, links.on_tag.is_some(), theme);
    with_trailing(clickable(span, tag, links.on_tag.as_ref()), trailing, theme)
}

/// A `[[wikilink]]` pill: clickable only when the body has a handler and the link resolves to
/// a post or document (a link to nothing stays muted and inert).
pub(super) fn wikilink<L: PostLookup>(target: &str, trailing: &str, lookup: &L, theme: &ThemeTokens, links: &super::BodyLinks) -> AnyElement {
    let resolves = lookup.store().is_none_or(|store| store.resolve_wikilink_target(target).is_some());
    let action = links.on_wikilink.as_ref().filter(|_| resolves);
    let pill = render_obsidian_pill(&lookup.resolve_wikilink(target), action.is_some(), theme);
    with_trailing(clickable(pill, target, action), trailing, theme)
}
