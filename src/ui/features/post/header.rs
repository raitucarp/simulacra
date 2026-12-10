//! Post header rows: repost banner and author identity/metadata row.

use super::consts::META_SEPARATOR;
use super::controls::{render_learn_badge, render_overflow_menu, PostCardHandlers};
use crate::domain::{Post, Profile, ProfileRole};
use crate::theme::ThemeTokens;
use crate::ui::atoms::render_role_badge;
use crate::ui::components::profile_name_link;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{div, AnyElement, Div, FontWeight, ParentElement, Styled};
use rust_i18n::t;

/// "<name> reposted" banner shown above a reposted thought.
pub(crate) fn render_repost_header(reposter_name: &str, theme: &ThemeTokens) -> Div {
    div()
        .flex()
        .items_center()
        .gap(theme.spacing_xs)
        .pb(theme.spacing_2xs)
        .child(
            div()
                .w(theme.font_size_xs)
                .h(theme.font_size_xs)
                .text_color(theme.text_muted)
                .child(Icon::new(LucideIcon::Repeat)),
        )
        .child(
            div()
                .font_family(theme.font_family_ui.clone())
                .text_size(theme.font_size_xs)
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_muted)
                .child(t!("post.reposted_by", name = reposter_name).to_string()),
        )
}

/// Top row: author name, handle, role badge, timestamp, and the "…" overflow menu.
pub(crate) fn render_author_row(
    post: &Post,
    author: &Profile,
    is_instant_repost: bool,
    theme: &ThemeTokens,
    handlers: &PostCardHandlers,
) -> Div {
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(theme.spacing_xs)
        .child(render_author_meta(post, author, is_instant_repost, theme, handlers.data.as_ref().and_then(|data| crate::ui::features::data::render_edited_mark(data, theme)))) // sb F2
        .children(handlers.data.as_ref().and_then(|data| crate::ui::features::data::render_replied_hint(data, theme))) // V12
        .children(super::countdown::render_countdown_chip(post, theme)) // Y7
        .children(handlers.data.as_ref().and_then(|data| crate::ui::features::data::render_rule_marks(post, data, theme))) // if-then posts
        .children(handlers.learn.status.map(|status| render_learn_badge(status, theme)))
        .child(div().flex_none().child(render_overflow_menu(post, handlers)))
}

/// `edited` follows the time ("· 1 Oct · edited"): it says when the post changed, so it reads
/// with the time rather than beside the "…" menu.
fn render_author_meta(post: &Post, author: &Profile, is_instant_repost: bool, theme: &ThemeTokens, edited: Option<AnyElement>) -> Div {
    let is_agent = matches!(author.role, ProfileRole::Agent { .. });
    let time_str = crate::ui::format::post_stamp(post.created_at);
    // Name, handle and time read as one phrase ("Name @handle · 21:41"), so the role badge
    // comes after them: in a narrow column the badge wraps to a second line, never the time
    // alone. A name or handle too long for a line of its own ends in an ellipsis.
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(theme.spacing_sm)
        .gap_y(theme.spacing_2xs)
        .child(profile_name_link(format_args!("name-{}", post.id), author, identity_text(author.name.clone(), theme).font_family(theme.font_family_display.clone()).text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary), theme))
        .child(profile_name_link(format_args!("handle-{}", post.id), author, identity_text(author.handle.clone(), theme).text_size(theme.font_size_xs).font_weight(FontWeight::NORMAL).text_color(theme.text_muted), theme))
        .child(meta_text(theme, theme.font_size_xs).child(format!("{META_SEPARATOR} {time_str}")))
        .children(edited.map(|mark| div().flex_none().flex().items_center().gap(theme.spacing_sm).child(meta_text(theme, theme.font_size_xs).child(META_SEPARATOR)).child(mark)))
        .when(is_agent, |this| this.child(div().flex_none().child(render_role_badge(&author.role, theme))))
        .when(is_instant_repost, |this| {
            this.child(meta_text(theme, theme.font_size_2xs).text_color(theme.accent_agent_text).child(t!("post.original_marker").to_string()))
        })
        .when(post.lifecycle.is_archived(), |this| this.child(meta_text(theme, theme.font_size_2xs).child(t!("data.archived_mark").to_string()))) // Y5: found by search
}

/// The author's name or handle: one line, cut with an ellipsis when it cannot fit.
fn identity_text(text: String, theme: &ThemeTokens) -> Div {
    div().min_w_0().truncate().font_family(theme.font_family_ui.clone()).child(text)
}

/// Muted metadata text (time, markers) at the given size, never wrapped.
fn meta_text(theme: &ThemeTokens, size: gpui_kit::Pixels) -> Div {
    div()
        .flex_shrink_0()
        .whitespace_nowrap()
        .text_size(size)
        .text_color(theme.text_muted)
}
