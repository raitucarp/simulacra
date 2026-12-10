//! How live tokens look in the editor: mentions and tags as coloured text in the line, links as
//! the same pill the feed shows (with the linked post's opening words).

use super::{LINK_TOKEN, MENTION_TOKEN};
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::input::InlineTokenContext;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

/// The renderer `Textarea::token` takes for the live tokens of a post editor.
pub fn assist_token(theme: &ThemeTokens) -> impl Fn(&InlineTokenContext, &mut Window, &mut App) -> Div + 'static {
    let theme = theme.clone();
    move |context, _, _| token_element(context, &theme)
}

fn token_element(context: &InlineTokenContext, theme: &ThemeTokens) -> Div {
    let token = context.token();
    let id = token.id().as_ref();
    let selected = context.is_selected();
    let base = div().flex().flex_none().items_center().h(context.line_height()).max_w(context.available_width()).overflow_hidden().when(selected, |this| this.bg(theme.hover_bg));
    if id.starts_with(LINK_TOKEN) {
        let pill = div()
            .flex()
            .items_center()
            .gap(theme.inline_gap)
            .px(theme.spacing_xs)
            .rounded(theme.radius_xs)
            .bg(theme.bg_elevated)
            .border(theme.border_width_hairline)
            .border_color(if selected { theme.border_selected } else { theme.border_subtle })
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.link_text)
            .child(Icon::new(LucideIcon::Link2).size(theme.font_size_xs))
            .child(div().min_w_0().text_ellipsis().child(token.label().clone()));
        return base.child(pill);
    }
    // Mentions take the agent colour and tags their own, as the feed shows them.
    debug_assert!(id.starts_with(MENTION_TOKEN) || id.starts_with(super::TAG_TOKEN));
    let color = if id.starts_with(MENTION_TOKEN) { theme.accent_agent_text } else { theme.tag_text };
    base.rounded(theme.radius_xs).font_weight(FontWeight::MEDIUM).text_color(color).child(token.label().clone())
}
