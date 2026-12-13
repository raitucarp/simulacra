//! Threads-style action bar (Heart, Reply, Repost, Quote, Refs, Share). Every action is a tab
//! stop pressed by click, Enter or Space, named for screen readers (with its count), and shows
//! its name as a tooltip on hover and on keyboard focus.

use crate::ui::components::{focus_tip, DevId, KeyboardStop};
use super::consts::{LIKE_BTN_ID_PREFIX, QUOTE_BTN_ID_PREFIX, REPLY_BTN_ID_PREFIX, REPOST_BTN_ID_PREFIX};
use super::controls::{render_refs_button, render_share_button, PostAction, PostCardHandlers, PostReference};
use crate::domain::{Post, Profile};
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::Icon;
use gpui_kit::{
    div, App, ClickEvent, Div, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Rgba, SharedString, StatefulInteractiveElement, Styled, Window,
};
use rust_i18n::t;

pub type ActionClickCallback = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Visual state of one counter button.
struct ActionLook {
    icon: LucideIcon,
    count: usize,
    is_active: bool,
    active_color: Rgba,
    /// What pressing it does ("Like", "Undo repost").
    label: String,
}

/// The accessible name: the action, then its count when there is one.
fn spoken_name(label: &str, count: usize) -> String {
    if count > 0 { t!("a11y.with_count", label = label, count = count).to_string() } else { label.to_string() }
}

/// Atomic Threads-style action button helper with tokenized typography and hover states.
fn render_action_btn(id: impl Into<ElementId>, look: ActionLook, theme: &ThemeTokens, on_click: PostAction) -> impl IntoElement {
    let id: ElementId = id.into();
    let active_color = look.active_color;
    let base_color = if look.is_active { active_color } else { theme.text_muted };
    let (hover_bg, tip) = (theme.hover_bg, SharedString::from(look.label.clone()));
    let hover_tip = tip.clone();
    let btn = div()
        .dev_id(id.clone())
        .min_h(theme.hit_target_min)
        .min_w(theme.hit_target_min)
        .flex()
        .items_center()
        .justify_center()
        .gap(theme.spacing_xs)
        .px(theme.spacing_xs)
        .rounded(theme.radius_sm)
        .cursor_pointer()
        .font_family(theme.font_family_mono.clone())
        .text_size(theme.font_size_xs)
        .font_weight(FontWeight::MEDIUM)
        .text_color(base_color)
        .hover(move |s| s.bg(hover_bg).text_color(active_color))
        .pressable(theme, spoken_name(&look.label, look.count), on_click)
        .tooltip(move |window, cx| Tooltip::new(hover_tip.clone()).build(window, cx))
        .child(Icon::new(look.icon).size(theme.font_size_md));
    let btn = if look.count > 0 { btn.child(look.count.to_string()) } else { btn };
    focus_tip(id, tip, move |handle| btn.track_focus(handle).into_any_element())
}

/// Whether the persona the user is acting as likes and has reposted the post (U-60: each
/// persona on its own).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ActingMarks {
    pub liked: bool,
    pub reposted: bool,
}

/// Full action bar for `post` wired to `handlers`; `refs` feeds the references menu.
pub(crate) fn render_action_bar(post: &Post, (author, marks): (&Profile, ActingMarks), refs: Vec<PostReference>, theme: &ThemeTokens, handlers: &PostCardHandlers) -> Div {
    let id = &post.id;
    let like_color = if marks.liked { theme.accent_brand } else { theme.text_secondary };
    let repost_color = if marks.reposted { theme.accent_success } else { theme.text_secondary };
    let (like_key, repost_key) = (if marks.liked { "a11y.unlike" } else { "a11y.like" }, if marks.reposted { "a11y.undo_repost" } else { "a11y.repost" });
    let like = ActionLook { icon: LucideIcon::Heart, count: post.likes, is_active: marks.liked, active_color: like_color, label: t!(like_key).to_string() };
    let reply = ActionLook { icon: LucideIcon::MessageSquare, count: post.replies_count, is_active: false, active_color: theme.accent_brand, label: t!("a11y.reply").to_string() };
    let repost = ActionLook { icon: LucideIcon::Repeat, count: post.reposts_count, is_active: marks.reposted, active_color: repost_color, label: t!(repost_key).to_string() };
    let quote = ActionLook { icon: LucideIcon::Edit, count: 0, is_active: false, active_color: theme.accent_dialectic, label: t!("a11y.quote").to_string() };
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(theme.spacing_lg)
        .pt(theme.spacing_xs)
        .child(render_action_btn(format!("{LIKE_BTN_ID_PREFIX}{id}"), like, theme, handlers.on_like.clone()))
        .child(render_action_btn(format!("{REPLY_BTN_ID_PREFIX}{id}"), reply, theme, handlers.on_reply.clone()))
        .child(render_action_btn(format!("{REPOST_BTN_ID_PREFIX}{id}"), repost, theme, handlers.on_repost.clone()))
        .child(render_action_btn(format!("{QUOTE_BTN_ID_PREFIX}{id}"), quote, theme, handlers.on_quote.clone()))
        .child(render_refs_button(post, refs, handlers.on_open_post.clone(), theme))
        .child(render_share_button(post, author, theme))
        .children(handlers.reactions.as_ref().map(|c| crate::ui::features::reactions::render_clap_button(&c.post_id, &c.clap, &c.on_event, theme)))
        .children(handlers.reactions.as_ref().map(|controls| crate::ui::features::reactions::render_add_reaction(controls, theme)))
        .children(handlers.credence.as_ref().and_then(|controls| crate::ui::features::thinking::credence::render_credence_chip(controls, theme)))
}
