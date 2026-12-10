//! The suggestion popover: a floating card under the token being typed (above it when the
//! window has no room below), one row per agent, tag or post, the chosen one highlighted.

use super::{ComposeAssist, Open};
use crate::domain::compose::assist::{Candidate, TriggerKind};
use crate::ui::atoms::render_profile_avatar;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::motion::{MotionExt, Speed};
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;

impl Render for ComposeAssist {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().id("compose-assist");
        let Some(start) = self.open.as_ref().map(|open| open.trigger.range.start) else { return root };
        let caret = self.input.read(cx).range_to_bounds(&(start..start));
        if self.settle > 0 {
            // The editor lays the new text out after this render: look again once it has.
            self.settle -= 1;
            cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
        let Some(caret) = caret else { return root };
        let Some(open) = self.open.as_ref() else { return root };
        let card = div().dev_id(dev_ids::COMPOSER_ASSIST).child(self.card(open, cx).fade_in(("compose-assist-card", start), Speed::Fast));
        let gap = point(Pixels::ZERO, self.theme.spacing_2xs);
        root.child(deferred(anchored().attach(caret, Anchor::BottomLeft).offset(gap).snap_to_window_with_margin(self.theme.spacing_md).child(card)).with_priority(1))
    }
}

impl ComposeAssist {
    fn card(&self, open: &Open, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = &self.theme;
        let rows = open.rows.iter().enumerate().map(|(index, row)| self.row(index, row, index == open.selected, cx));
        let hint = div().px(theme.spacing_sm).pt(theme.spacing_2xs).text_size(theme.font_size_2xs).text_color(theme.text_muted).child(t!("composer.assist.hint").to_string());
        div()
            .id("compose-assist-card")
            .occlude()
            .w(theme.compose_assist_width)
            .flex()
            .flex_col()
            .py(theme.spacing_2xs)
            .rounded(theme.radius_lg)
            .bg(theme.bg_card)
            .border(theme.border_width_hairline)
            .border_color(theme.border)
            .shadow_lg()
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .children(rows)
            .child(hint)
    }

    fn row(&self, index: usize, row: &Candidate, selected: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = &self.theme;
        let hover_bg = theme.hover_bg;
        let title = div().min_w_0().text_ellipsis().whitespace_nowrap().font_weight(FontWeight::SEMIBOLD).text_size(theme.font_size_sm).text_color(theme.text_primary).child(row.title.clone());
        let detail = div().min_w_0().text_ellipsis().whitespace_nowrap().text_size(theme.font_size_xs).text_color(theme.text_muted).child(row.detail.clone());
        div()
            .id(dev_ids::item(dev_ids::COMPOSER_ASSIST_ROW, &index.to_string()))
            .mx(theme.spacing_2xs)
            .px(theme.spacing_xs)
            .py(theme.spacing_xs)
            .flex()
            .items_center()
            .gap(theme.spacing_sm)
            .rounded(theme.radius_md)
            .cursor_pointer()
            .when(selected, |this| this.bg(hover_bg))
            .hover(move |style| style.bg(hover_bg))
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if let (true, Some(open)) = (*hovered, this.open.as_mut()) {
                    if open.selected != index {
                        open.selected = index;
                        cx.notify();
                    }
                }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
                this.pick(index, window, cx);
            }))
            .child(self.leading(row))
            .child(div().flex_1().min_w_0().flex().flex_col().child(title).child(detail))
    }

    /// The face of an agent or a post's author, or the tag mark.
    fn leading(&self, row: &Candidate) -> Div {
        let theme = &self.theme;
        let size = theme.avatar_size_md;
        match (&row.avatar, row.kind) {
            (Some(profile), _) => render_profile_avatar(profile, size, theme).flex_none(),
            (None, kind) => {
                let icon = if kind == TriggerKind::Hashtag { LucideIcon::Hash } else { LucideIcon::Link2 };
                div().flex_none().size(size).flex().items_center().justify_center().rounded(theme.radius_full).bg(theme.bg_elevated).border(theme.border_width_hairline).border_color(theme.border_subtle).text_color(theme.accent_agent_text).child(Icon::new(icon).size(theme.font_size_md))
            }
        }
    }
}

