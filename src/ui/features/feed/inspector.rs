//! Focus Thread & Epistemic Inspector pane: the conversation around the selected post.

use super::callbacks::PostCallbacks;
use super::consts::{INSPECTOR_REPLY_PAGE, INSPECTOR_SCROLL_ID, MAX_INSPECTOR_NESTED_REPLIES, MAX_INSPECTOR_REPLIES};
use super::inspector_header::{render_inspector_header, render_quick_reply_bar};
use super::inspector_outline::{render_outline_pane, InspectorCallback, InspectorView};
use crate::domain::views::PostView;
use super::inspector_related::render_related;
use super::inspector_replies::conversation_children;
use super::params::ToggleRepliesCallback;
use crate::domain::preferences::ReadingWidth;
use crate::domain::{Post, PostId};
use crate::state::{build_conversation, AppState, Conversation, ReplyLimits};
use crate::theme::ThemeTokens;
use crate::ui::components::{art_state, ArtState};
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{div, Div, InteractiveElement, IntoElement, ParentElement, Pixels, StatefulInteractiveElement, Styled};
use rust_i18n::t;
use std::rc::Rc;

/// Shared inputs of the inspector renderers.
pub(crate) struct InspectorContext<'a> {
    pub state: &'a AppState,
    pub theme: &'a ThemeTokens,
    pub callbacks: &'a PostCallbacks,
    /// Whether every reply is shown instead of the collapsed preview.
    pub expanded: bool,
    pub on_toggle_replies: Rc<ToggleRepliesCallback>,
    /// sb C2: cards or outline, the outline's memory and focus, and the commands they send.
    pub view: &'a InspectorView,
    pub on_inspector: InspectorCallback,
    /// Posts nearest the focused post in meaning (shown under the conversation).
    pub related: &'a [crate::state::semantic::SemanticHit],
}

impl InspectorContext<'_> {
    /// Reply caps for the current expansion state: the preview, else whole pages of rows.
    pub(crate) fn limits(&self, focused: &PostId) -> ReplyLimits {
        if !self.expanded {
            return ReplyLimits { direct: MAX_INSPECTOR_REPLIES, nested: MAX_INSPECTOR_NESTED_REPLIES, rows: usize::MAX };
        }
        let pages = 1 + self.view.more_pages(focused);
        ReplyLimits { rows: pages.saturating_mul(INSPECTOR_REPLY_PAGE), ..ReplyLimits::UNLIMITED }
    }

    /// U-37: the line length the reading-width preference asks for, for post text.
    pub(crate) fn measure(&self) -> Pixels {
        match self.state.preferences().appearance.reading_width {
            ReadingWidth::Narrow => self.theme.reader_measure_narrow_width,
            ReadingWidth::Comfortable => self.theme.reader_measure_width,
            ReadingWidth::Wide => self.theme.reader_measure_wide_width,
        }
    }
}

/// Inspector pane: header, scrollable conversation, and quick reply bar.
pub(crate) fn render_inspector_pane(ctx: &InspectorContext<'_>, focused: Option<&Post>) -> Div {
    let theme = ctx.theme;
    let conversation = focused.map(|post| build_conversation(ctx.state, post, ctx.limits(&post.id)));
    let replies_count = conversation.as_ref().map(|c| c.direct_total);
    let list = focused.and_then(|post| super::inspector_views::render_thread_view(ctx, post)); // epic W
    let body = match (ctx.view.mode, focused, ctx.view.argument.clone(), list) {
        (_, _, _, Some(list)) => list,
        (PostView::Outline, Some(post), _, _) => render_outline_pane(ctx.state, post, ctx.view, &ctx.on_inspector, theme).into_any_element(),
        (PostView::Argument, Some(_), Some(argument), _) => argument.into_any_element(),
        _ => render_thread_scroll(ctx, conversation.as_ref()).into_any_element(),
    };
    div()
        .w_full()
        .h_full()
        .flex()
        .flex_col()
        .bg(theme.bg_app)
        .when(focused.is_some(), |this| this.child(render_inspector_header(theme, replies_count, ctx.view.mode, &ctx.on_inspector))) // P18: no View without a thread
        .child(body)
        .when_some(focused, |this, root| {
            this.child(render_quick_reply_bar(root, ctx.state.author_of(root), theme, ctx.callbacks.on_reply.clone()))
        })
}

/// Scrollable conversation (ancestors, focused post, replies) or the empty state. P17: the
/// scroll is the shell's handle, so each thread opens where it was left (a new one at its top).
fn render_thread_scroll(ctx: &InspectorContext<'_>, conversation: Option<&Conversation<'_>>) -> impl IntoElement {
    let theme = ctx.theme;
    let (is_empty, has_posts) = (conversation.is_none(), ctx.state.current_network_posts().next().is_some());
    let list = div()
        .id(INSPECTOR_SCROLL_ID)
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&ctx.view.scroll)
        .flex()
        .flex_col()
        .when_some(conversation, |this, c| this.children(conversation_children(ctx, c)).children(render_related(ctx.related, ctx.callbacks, theme)))
        .when(is_empty && !has_posts, |this| this.p(theme.panel_padding).child(super::inspector_start::render_start(ctx))) // P18: what to do first
        .when(is_empty && has_posts, |this| {
            let art = Illustration::empty(EmptyKey::InspectorIdle).width(theme.art_empty_width);
            let state = ArtState::titled(art, t!("feed.select_to_inspect").to_string(), t!("art.inspector_idle_hint").to_string());
            this.p(theme.panel_padding).items_center().justify_center().child(art_state(state, theme))
        });
    div().relative().flex_1().min_h_0().child(list).vertical_scrollbar(&ctx.view.scroll)
}
