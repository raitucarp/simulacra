//! A single card in the random sparks discovery feed.

use crate::domain::{Post, Profile};
use crate::theme::ThemeTokens;
use crate::ui::components::{profile_avatar, profile_name_link, DevId, KeyboardStop};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::molecules::post_item::{render_body_tokens, BodyLinks, PostLookup};
use gpui_kit::base::StyledExt;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

fn render_author(post: &Post, author: &Profile, theme: &ThemeTokens) -> Div {
    div()
        .flex()
        .min_w_0()
        .items_center()
        .gap(theme.spacing_xs_plus)
        .child(div().flex_none().child(profile_avatar(format_args!("spark-{}", post.id), author, theme.avatar_size_sm, theme)))
        .child(profile_name_link(
            format_args!("spark-name-{}", post.id),
            author,
            div()
                .min_w_0()
                .truncate()
                .font_family(theme.font_family_display.clone())
                .text_size(theme.font_size_label)
                .font_bold()
                .text_color(theme.text_primary)
                .child(author.name.clone()),
            theme,
        ))
        .child(profile_name_link(
            format_args!("spark-handle-{}", post.id),
            author,
            div()
                .min_w_0()
                .truncate()
                .font_family(theme.font_family_ui.clone())
                .text_size(theme.font_size_label)
                .text_color(theme.text_muted)
                .child(author.handle.clone()),
            theme,
        ))
}

fn render_item_header(post: &Post, author: &Profile, theme: &ThemeTokens) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(theme.inline_gap)
        .child(render_author(post, author, theme))
        .child(
            div()
                .flex_none()
                .text_size(theme.font_size_label)
                .text_color(theme.text_muted)
                .child(crate::ui::format::post_stamp(post.created_at)),
        )
}

/// Icon plus an optional count (hidden when zero).
fn render_stat(icon: LucideIcon, count: Option<String>, theme: &ThemeTokens) -> Div {
    div()
        .flex()
        .items_center()
        .gap(theme.spacing_xs)
        .child(Icon::new(icon).size(theme.icon_size_sm))
        .when_some(count, |this, count| this.child(count))
}

fn render_stats(post: &Post, theme: &ThemeTokens) -> Div {
    let likes = (post.likes > 0).then(|| post.likes.to_string());
    let replies = (post.replies_count > 0).then(|| post.replies_count.to_string());
    let links = (!post.linked_posts.is_empty()).then(|| post.linked_posts.len().to_string());
    div()
        .flex()
        .items_center()
        .gap(theme.spacing_md)
        .pt(theme.spacing_2xs)
        .text_size(theme.font_size_label)
        .text_color(theme.text_muted)
        .child(render_stat(LucideIcon::Heart, likes, theme))
        .child(render_stat(LucideIcon::MessageSquare, replies, theme))
        .child(render_stat(LucideIcon::GitBranch, links, theme))
}

/// Renders one spark card with author header, wikilink-aware body and engagement stats; with
/// `on_open` a click opens the post in the stream and the inspector (only then does it take
/// the pointer and a hover fill).
pub(super) fn render_spark_item<L: PostLookup>(post: &Post, lookup: L, theme: &ThemeTokens, on_open: Option<super::OpenSparkCallback>) -> AnyElement {
    let id = post.id.clone();
    div()
        .dev_id(dev_ids::item(dev_ids::SPARK_CARD, post.id.as_str()))
        .w_full()
        .p(theme.card_padding)
        .rounded(theme.radius_md)
        .border(theme.border_width_hairline)
        .border_color(theme.border)
        .bg(theme.bg_app)
        .when_some(on_open, |card, open| card.cursor_pointer().hover(move |s| s.bg(theme.hover_bg)).pressable(theme, crate::ui::components::keyboard_stop::spoken_excerpt(&post.content), std::rc::Rc::new(move |window, cx| open(id.clone(), window, cx))))
        .flex()
        .flex_col()
        .gap(theme.spacing_xs_plus)
        .child(render_item_header(post, lookup.author_of(post), theme))
        .child(div().w_full().child(render_body_tokens(&lookup.body_tokens(post), lookup, theme, &BodyLinks::default().scoped(post.id.to_string()))))
        .child(render_stats(post, theme))
        .into_any_element()
}
