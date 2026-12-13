//! Conversation cards: ancestor chain → focused post → its reply tree joined by the threadline
//! (P19) → "show more" → "Links here", Properties and the post's other parts.

use super::callbacks::CardMode;
use super::consts::{INSPECTOR_REPLY_PAGE, MAX_INSPECTOR_NESTED_REPLIES, MAX_INSPECTOR_REPLIES, MORE_REPLIES_BUTTON_ID, TOGGLE_REPLIES_BUTTON_ID};
use super::inspector::InspectorContext;
use super::inspector_grounding::render_grounding_callout;
use super::inspector_outline::InspectorCommand;
use crate::domain::post::repeat_ask;
use crate::domain::{Post, ProfileId};
use crate::i18n::t_count;
use crate::state::{build_conversation, Conversation, ReplyLimits};
use crate::ui::components::Activate;
use crate::ui::features::data::DataEvent;
use crate::ui::features::post::{render_extras_detail, BehindPost, ThreadlineStyle};
use crate::ui::features::properties::inspector::{render_properties_section, PropertiesFold};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::{div, AnyElement, App, IntoElement, ParentElement, Styled, Window};
use rust_i18n::t;
use std::rc::Rc;

/// Threadline style from whether the card connects upward and downward.
fn style_for(has_top: bool, has_bottom: bool) -> ThreadlineStyle {
    match (has_top, has_bottom) {
        (false, false) => ThreadlineStyle::None,
        (false, true) => ThreadlineStyle::ParentHasReplies,
        (true, true) => ThreadlineStyle::MiddleReply,
        (true, false) => ThreadlineStyle::LastReply,
    }
}

fn card(ctx: &InspectorContext<'_>, post: &Post, style: ThreadlineStyle) -> AnyElement {
    let mode = CardMode { is_focused: false, style, selectable: true, focus: None, measure: Some(ctx.measure()) };
    ctx.callbacks.render_post(post, ctx.state, ctx.theme, mode)
}

/// Every card of the conversation, in reading order.
pub(crate) fn conversation_children(ctx: &InspectorContext<'_>, conversation: &Conversation<'_>) -> Vec<AnyElement> {
    let missing = conversation.parent_missing;
    let mut children: Vec<AnyElement> = super::inspector_gone::render_parent_gone(ctx, missing).into_iter().collect(); // #456: a trashed parent
    children.extend(conversation.ancestors.iter().enumerate().map(|(idx, ancestor)| card(ctx, ancestor, style_for(idx > 0 || missing, true))));
    children.push(focused_card(ctx, conversation));
    match super::inspector_tree::render_reply_tree(ctx, &conversation.rows) {
        Some(tree) => children.push(tree), // P19
        None => children.push(render_grounding_callout(ctx, conversation.focused).into_any_element()),
    }
    children.extend(replies_toggle(ctx, conversation));
    let post = conversation.focused;
    children.extend(super::inspector_links::render_links_here(ctx, post)); // N1, P19: one "Links here"
    let on_command = ctx.on_inspector.clone();
    let fold = PropertiesFold { open: ctx.view.properties_open, on_show: Rc::new(move |open, window, cx| on_command(InspectorCommand::ShowProperties(open), window, cx)) };
    children.extend(render_properties_section(ctx.state, post, ctx.callbacks.data.as_ref(), &fold, ctx.theme)); // post properties
    children.extend(super::inspector_margin::render_margin_notes(ctx, post).map(IntoElement::into_any_element)); // N2
    children.extend(super::inspector_answers::render_question_answers(ctx, post).map(IntoElement::into_any_element)); // N9
    children.extend(super::inspector_rules::render_rules(ctx, post).map(IntoElement::into_any_element)); // if-then posts
    children
}

/// The inspected post, elevated, joined to its ancestor chain and down to its replies.
fn focused_card(ctx: &InspectorContext<'_>, conversation: &Conversation<'_>) -> AnyElement {
    let has_top = !conversation.ancestors.is_empty() || conversation.parent_missing;
    let style = style_for(has_top, !conversation.rows.is_empty());
    let mode = CardMode { is_focused: true, style, selectable: false, focus: None, measure: Some(ctx.measure()) };
    let behind = behind_card(ctx, conversation.focused).map(IntoElement::into_any_element);
    let extras: Vec<AnyElement> = behind.into_iter().chain(super::inspector_depth::render_depth(ctx, conversation.focused).map(IntoElement::into_any_element)).collect(); // N5
    let line = (!conversation.rows.is_empty() && !extras.is_empty()).then(|| super::inspector_tree::rule_line(ctx.theme));
    let card = ctx.callbacks.render_post(conversation.focused, ctx.state, ctx.theme, mode);
    div().w_full().bg(ctx.theme.bg_elevated).child(card).child(div().relative().children(line).children(extras)).into_any_element()
}

/// "Behind this post" (U-17), with "Ask <agent> again" on an agent's post that can be asked again.
fn behind_card(ctx: &InspectorContext<'_>, post: &Post) -> Option<impl IntoElement> {
    let author = ctx.state.author_of(post);
    let name_of = |id: &ProfileId| ctx.state.user_profiles.iter().find(|profile| &profile.id == id).map(|profile| profile.name.clone());
    let askable = author.is_agent() && repeat_ask(post).is_some();
    let ask_again = ctx.callbacks.data.as_ref().filter(|_| askable).map(|data| {
        let (on_event, id) = (data.on_event.clone(), post.id.clone());
        Rc::new(move |window: &mut Window, cx: &mut App| on_event(DataEvent::AskAgain(id.clone()), window, cx)) as Activate
    });
    let view = BehindPost { post, author, name_of: &name_of, ask_again };
    render_extras_detail(&view, ctx.theme, ctx.callbacks.links.on_source.as_ref())
}

/// While collapsed "Show N more replies" expands; once expanded it adds a page of a long
/// thread, beside "Show fewer replies" (shown whenever the preview would hide some).
fn replies_toggle(ctx: &InspectorContext<'_>, conversation: &Conversation<'_>) -> Option<AnyElement> {
    let expanded = ctx.expanded;
    let more = (conversation.hidden > 0).then(|| {
        let window = if expanded { conversation.rows.len() + INSPECTOR_REPLY_PAGE } else { INSPECTOR_REPLY_PAGE };
        let shown = conversation.total.min(window).saturating_sub(conversation.rows.len()); // what the click reveals
        let (on_toggle, on_command, id) = (ctx.on_toggle_replies.clone(), ctx.on_inspector.clone(), conversation.focused.id.clone());
        let button = Button::new(if expanded { MORE_REPLIES_BUTTON_ID } else { TOGGLE_REPLIES_BUTTON_ID }).ghost().small().icon(Icon::new(LucideIcon::ChevronDown));
        let button = button.label(t_count("feed.show_more_replies", shown));
        button.on_click(move |_, window, cx| if expanded { on_command(InspectorCommand::MoreReplies(id.clone()), window, cx) } else { on_toggle(window, cx) })
    });
    let fewer = (expanded && collapsible(ctx, conversation)).then(|| {
        let on_toggle = ctx.on_toggle_replies.clone();
        let button = Button::new(TOGGLE_REPLIES_BUTTON_ID).ghost().small().icon(Icon::new(LucideIcon::ChevronUp));
        button.label(t!("feed.show_fewer_replies").to_string()).on_click(move |_, window, cx| on_toggle(window, cx))
    });
    if more.is_none() && fewer.is_none() {
        return None;
    }
    let theme = ctx.theme;
    Some(div().w_full().px(theme.panel_padding).py(theme.spacing_sm).flex().flex_wrap().gap(theme.spacing_xs).children(more).children(fewer).into_any_element())
}

/// Whether the collapsed preview would hide any of the replies shown now.
fn collapsible(ctx: &InspectorContext<'_>, conversation: &Conversation<'_>) -> bool {
    let preview = ReplyLimits { direct: MAX_INSPECTOR_REPLIES, nested: MAX_INSPECTOR_NESTED_REPLIES, rows: usize::MAX };
    build_conversation(ctx.state, conversation.focused, preview).hidden > 0
}
