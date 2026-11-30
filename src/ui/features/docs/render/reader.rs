//! The reading pane: the rows of the open page in the reading measure.

use super::blocks::{block_element, heading};
use super::ctx::BlockCtx;
use super::table::table_row;
use crate::docs::Block;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::docs::actions::{DocsAction, Send};
use crate::ui::features::docs::layout::DocsLayout;
use crate::ui::features::docs::panel::{
    DocsPanel, FollowLink, NextLink, PageDown, PageUp, PreviousLink, ScrollDown, ScrollToBottom, ScrollToTop, ScrollUp, READER_KEY_CONTEXT,
};
use crate::ui::features::docs::rows::{Frame, Row, RowKind};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;

const TAB_ORDER: isize = 0;

/// Space under a row, by what it shows.
fn space_after(row: &Row, theme: &ThemeTokens) -> Pixels {
    match &row.kind {
        RowKind::TableRow(table) if !table.last => Pixels::ZERO,
        RowKind::TableRow(_) | RowKind::Block(Block::Screenshot(_) | Block::ScreenshotGrid { .. } | Block::Cards { .. } | Block::Callout { .. }) => theme.spacing_xl,
        RowKind::Heading { .. } | RowKind::Accordion { .. } | RowKind::Tabs { .. } => theme.spacing_sm,
        RowKind::Header | RowKind::Contents | RowKind::Footer => Pixels::ZERO,
        RowKind::Block(_) => theme.spacing_md,
    }
}

/// Space above a heading.
fn space_before(row: &Row, theme: &ThemeTokens) -> Pixels {
    match &row.kind {
        RowKind::Heading { level, .. } if *level <= 2 => theme.spacing_lg,
        RowKind::Heading { .. } if row.frames.is_empty() => theme.spacing_sm,
        _ => Pixels::ZERO,
    }
}

/// `content` inside its frames: a step's number and line, a panel's edge.
fn framed(frames: &[Frame], content: Div, theme: &ThemeTokens) -> Div {
    frames.iter().rev().fold(content, |content, frame| match frame {
        Frame::Panel => div().w_full().pl(theme.spacing_md).border_l(theme.border_width_hairline).border_color(theme.border).child(content),
        Frame::Step { number, first, last } => {
            let line = div().absolute().top_0().bottom_0().w(theme.border_width_hairline).bg(if *last { theme.bg_transparent } else { theme.border });
            let mark = first.then(|| step_mark(*number, theme));
            let gutter = div().relative().flex_none().w(theme.docs_step_marker_size).flex().justify_center().child(line).children(mark);
            div().w_full().flex().gap(theme.spacing_md).child(gutter).child(content.flex_1().min_w_0())
        }
    })
}

fn step_mark(number: usize, theme: &ThemeTokens) -> Div {
    div()
        .relative()
        .size(theme.docs_step_marker_size)
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius_full)
        .border(theme.border_width_hairline)
        .border_color(theme.border)
        .bg(theme.bg_elevated)
        .text_size(theme.font_size_xs)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.text_primary)
        .child(number.to_string())
}

impl DocsPanel {
    fn render_row(&self, at: usize, layout: DocsLayout, send: &Send) -> AnyElement {
        let Some((page, row)) = self.page.as_ref().and_then(|page| Some((page, page.rows.get(at)?))) else { return div().into_any_element() };
        let theme = &self.theme;
        let ctx = BlockCtx::new(theme, at, send, self.link_cursor, layout.compact);
        let content = match &row.kind {
            RowKind::Header => self.render_header(&page.page, layout.compact, send),
            RowKind::Contents if layout.rail => div(),
            RowKind::Contents => self.render_contents_inline(send),
            RowKind::Block(block) => div().child(block_element(block, &ctx)),
            RowKind::Heading { level, text, .. } => div().child(heading(*level, text, &ctx)),
            RowKind::TableRow(row) => table_row(row, &ctx),
            RowKind::Tabs { id, labels, active } => super::contents::tab_bar(id, labels, *active, &ctx),
            RowKind::Accordion { id, title, open } => super::contents::accordion(id, title, *open, &ctx),
            RowKind::Footer => self.render_footer(send),
        };
        let spaced = div().w_full().min_w_0().pt(space_before(row, theme)).pb(space_after(row, theme)).child(content.w_full());
        let column = div().w_full().max_w(self.measure()).child(framed(&row.frames, spaced, theme));
        div().w_full().flex().justify_center().px(theme.panel_padding).child(column).into_any_element()
    }

    /// The reading pane.
    pub(super) fn render_reader(&self, layout: DocsLayout, send: &Send, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let rows = self.page.as_ref().map(|page| page.list.clone());
        let row_send = send.clone();
        let body = rows.clone().map(|rows| list(rows, cx.processor(move |this: &mut Self, at: usize, _, _| this.render_row(at, layout, &row_send))).size_full());
        let pane = div()
            .image_cache(self.images.clone())
            .dev_id(dev_ids::DOCS_READER)
            .role(Role::Article)
            .key_context(READER_KEY_CONTEXT)
            .track_focus(&self.reader_focus)
            .tab_index(TAB_ORDER)
            .relative()
            .size_full()
            .font_family(theme.font_family_body.clone())
            .on_action(cx.listener(|this, _: &ScrollUp, _, cx| this.scroll_lines(false, cx)))
            .on_action(cx.listener(|this, _: &ScrollDown, _, cx| this.scroll_lines(true, cx)))
            .on_action(cx.listener(|this, _: &PageUp, _, cx| this.scroll_page(false, cx)))
            .on_action(cx.listener(|this, _: &PageDown, _, cx| this.scroll_page(true, cx)))
            .on_action(cx.listener(|this, _: &ScrollToTop, _, cx| this.scroll_to_edge(false, cx)))
            .on_action(cx.listener(|this, _: &ScrollToBottom, _, cx| this.scroll_to_edge(true, cx)))
            .on_action(cx.listener(|this, _: &NextLink, _, cx| this.step_link(true, cx)))
            .on_action(cx.listener(|this, _: &PreviousLink, _, cx| this.step_link(false, cx)))
            .on_action(cx.listener(|this, _: &FollowLink, window, cx| if let Some(number) = this.link_cursor { this.act(DocsAction::FollowLink(number), window, cx) }))
            .children(body);
        match rows {
            Some(rows) => pane.vertical_scrollbar(&rows).into_any_element(),
            None => pane.into_any_element(),
        }
    }
}
