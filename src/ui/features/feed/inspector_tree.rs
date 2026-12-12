//! P19 (U-48): the focused post's replies as a tree. The answers to a post sit in a column under
//! it whose left rule carries its threadline down, one indent per level. Past
//! [`MAX_THREAD_DEPTH`] replies line up at the deepest level: a reply right under the post it
//! answers joins it with the card threadline, any other one opens with "Replying to @name".

use super::callbacks::CardMode;
use super::consts::MAX_THREAD_DEPTH;
use super::inspector::InspectorContext;
use crate::domain::Post;
use crate::state::ReplyRow;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::post::ThreadlineStyle;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use crate::theme::ThemeTokens;
use gpui_kit::{div, AnyElement, Div, IntoElement, ParentElement, Pixels, Styled};
use rust_i18n::t;

/// One reply with how it joins the rows around it.
struct Placed<'r, 'a> {
    row: &'r ReplyRow<'a>,
    style: ThreadlineStyle,
    /// Whether it opens with "Replying to @name" (the post it answers is not right above).
    replying_to: bool,
}

/// The tree under the focused post, or nothing without replies.
pub(super) fn render_reply_tree(ctx: &InspectorContext<'_>, rows: &[ReplyRow<'_>]) -> Option<AnyElement> {
    if rows.is_empty() {
        return None;
    }
    let placed = place(rows);
    Some(column(ctx, &placed, 1).dev_id(dev_ids::THREAD_REPLIES).into_any_element())
}

/// How each row joins its neighbours: indented rows hang from their parent's column rule; the
/// flattened rows past the deepest level join with the card threadline when they follow on.
fn place<'r, 'a>(rows: &'r [ReplyRow<'a>]) -> Vec<Placed<'r, 'a>> {
    let follows = |at: usize| at == 0 || rows[at - 1].post.id == rows[at].parent.id;
    let answered = |at: usize| rows.get(at + 1).is_some_and(|next| next.parent.id == rows[at].post.id);
    let style = |top: bool, bottom: bool| match (top, bottom) {
        (false, false) => ThreadlineStyle::None,
        (false, true) => ThreadlineStyle::ParentHasReplies,
        (true, true) => ThreadlineStyle::MiddleReply,
        (true, false) => ThreadlineStyle::LastReply,
    };
    let placed = rows.iter().enumerate().map(|(at, row)| {
        let flat = row.depth > MAX_THREAD_DEPTH;
        Placed { row, style: style(flat && follows(at), answered(at)), replying_to: flat && !follows(at) }
    });
    placed.collect()
}

/// Where a card's threadline runs: the middle of its avatar column.
fn rule_offset(theme: &ThemeTokens) -> Pixels {
    theme.panel_padding + theme.post_avatar_col_width * 0.5 - theme.border_width_threadline * 0.5
}

/// The threadline carried down past what sits under the focused card (its depth dial, "Behind
/// this post"), so it reaches the replies unbroken.
pub(super) fn rule_line(theme: &ThemeTokens) -> Div {
    div().absolute().top_0().bottom_0().left(rule_offset(theme)).w(theme.border_width_threadline).bg(theme.border_subtle)
}

/// The rows of one level in a column whose left rule continues the threadline of the post above.
fn column(ctx: &InspectorContext<'_>, placed: &[Placed<'_, '_>], level: usize) -> Div {
    let theme = ctx.theme;
    div().ml(rule_offset(theme)).border_l(theme.border_width_threadline).border_color(theme.border_subtle).flex().flex_col().children(level_children(ctx, placed, level))
}

/// Each row of a level followed by the column of its answers (flat once at the deepest level).
fn level_children(ctx: &InspectorContext<'_>, placed: &[Placed<'_, '_>], level: usize) -> Vec<AnyElement> {
    let mut children = Vec::new();
    let mut at = 0;
    while at < placed.len() {
        let end = if level < MAX_THREAD_DEPTH { subtree_end(placed, at) } else { at + 1 };
        children.push(reply_card(ctx, &placed[at]));
        if end > at + 1 {
            children.push(column(ctx, &placed[at + 1..end], level + 1).into_any_element());
        }
        at = end;
    }
    children
}

/// The index past the last row answering, at any depth, the row at `at`.
fn subtree_end(placed: &[Placed<'_, '_>], at: usize) -> usize {
    let depth = placed[at].row.depth;
    placed[at + 1..].iter().position(|item| item.row.depth <= depth).map_or(placed.len(), |offset| at + 1 + offset)
}

fn reply_card(ctx: &InspectorContext<'_>, item: &Placed<'_, '_>) -> AnyElement {
    let mode = CardMode { is_focused: false, style: item.style, selectable: true, focus: None, measure: Some(ctx.measure()) };
    let card = ctx.callbacks.render_post(item.row.post, ctx.state, ctx.theme, mode);
    if !item.replying_to {
        return card;
    }
    div().w_full().flex().flex_col().child(replying_to(ctx, item.row.parent)).child(card).into_any_element()
}

/// "Replying to @name" over a reply whose parent is not the post right above it.
fn replying_to(ctx: &InspectorContext<'_>, parent: &Post) -> Div {
    let theme = ctx.theme;
    let handle = ctx.state.author_of(parent).handle.clone();
    let indent = theme.panel_padding + theme.post_avatar_col_width + theme.spacing_md;
    div()
        .pl(indent)
        .pr(theme.panel_padding)
        .pt(theme.spacing_xs)
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .text_size(theme.font_size_xs)
        .text_color(theme.text_muted)
        .child(Icon::new(LucideIcon::MessageSquareReply).size(theme.icon_size_xs))
        .child(t!("feed.replying_to", handle = handle).to_string())
}
