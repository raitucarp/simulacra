//! The page's contents (a rail, or a fold under the title), and the bars of its own parts: tabs
//! and accordions.

use super::ctx::BlockCtx;
use crate::theme::ThemeTokens;
use crate::ui::components::{choice_chip, observed, DevId};
use crate::ui::dev_ids;
use crate::ui::features::docs::actions::{DocsAction, Send};
use crate::ui::features::docs::panel::DocsPanel;
use crate::ui::features::forge::widgets::KeyboardStop;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

const ENTRY_ID: &str = "docs-toc";
const RAIL_ID: &str = "docs-toc-scroll";
const TAB_ID: &str = "docs-tab";
/// Level of the outermost entries.
const TOP_LEVEL: u8 = 2;
/// Fewest entries worth listing.
const MIN_ENTRIES: usize = 2;

/// A control that sends `action` on click, Enter and Space.
fn sending(element: Stateful<Div>, action: DocsAction, send: &Send, theme: &ThemeTokens) -> Stateful<Div> {
    let (click, key, on_key) = (send.clone(), send.clone(), action.clone());
    element.cursor_pointer().keyboard_stop(theme, Rc::new(move |window, cx| key(on_key.clone(), window, cx))).on_click(move |_, window, cx| click(action.clone(), window, cx))
}

/// A bar of tabs.
pub(super) fn tab_bar(id: &str, labels: &[String], active: usize, ctx: &BlockCtx<'_>) -> Div {
    let tabs = labels.iter().enumerate().map(|(at, label)| {
        let (send, action) = (ctx.send.clone(), DocsAction::Tab(id.to_string(), at));
        choice_chip(SharedString::from(format!("{TAB_ID}-{id}-{at}")), label, at == active, ctx.theme, move |window, cx| send(action.clone(), window, cx)).role(Role::Tab).aria_selected(at == active)
    });
    div().flex().flex_wrap().gap(ctx.theme.spacing_xs).children(tabs)
}

/// The head of an accordion section.
pub(super) fn accordion(id: &str, title: &str, open: bool, ctx: &BlockCtx<'_>) -> Div {
    let theme = ctx.theme;
    let hover_bg = theme.hover_bg;
    let icon = if open { LucideIcon::ChevronDown } else { LucideIcon::ChevronRight };
    let head = div()
        .id(SharedString::from(format!("{TAB_ID}-{id}")))
        .aria_expanded(open)
        .w_full()
        .p(theme.spacing_sm)
        .flex()
        .items_center()
        .gap(theme.spacing_xs)
        .rounded(theme.radius_sm)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .hover(move |style| style.bg(hover_bg))
        .child(Icon::new(icon).size(theme.icon_size_md).text_color(theme.text_muted))
        .child(div().flex_1().min_w_0().text_size(theme.font_size_base).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(title.to_string()));
    div().child(sending(head, DocsAction::Accordion(id.to_string()), ctx.send, theme))
}

impl DocsPanel {
    /// One line per heading, the one being read marked.
    fn contents_entries(&self, send: &Send) -> Vec<Stateful<Div>> {
        let Some(page) = &self.page else { return Vec::new() };
        let theme = &self.theme;
        let current = page.section();
        page.page.toc.iter().map(|entry| {
            let (active, hover) = (current == Some(entry.anchor.as_str()), theme.text_primary);
            let line = div()
                .id(SharedString::from(format!("{ENTRY_ID}-{}", entry.anchor)))
                .role(Role::Link)
                .w_full()
                .py(theme.spacing_2xs)
                .pl(theme.spacing_sm + theme.docs_tree_indent * f32::from(entry.level.saturating_sub(TOP_LEVEL)))
                .pr(theme.spacing_xs)
                .rounded(theme.radius_xs)
                .text_size(theme.font_size_xs)
                .line_height(relative(theme.line_height_body))
                .text_color(if active { theme.accent_brand_text } else { theme.text_muted })
                .when(active, |line| line.font_weight(FontWeight::SEMIBOLD))
                .hover(move |style| style.text_color(hover))
                .child(entry.text.clone());
            sending(line, DocsAction::Section(entry.anchor.clone()), send, theme)
        }).collect()
    }

    fn has_contents(&self) -> bool {
        self.page.as_ref().is_some_and(|page| page.page.toc.len() >= MIN_ENTRIES)
    }

    fn contents_title(&self) -> Div {
        let theme = &self.theme;
        div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("docs.on_this_page").to_string())
    }

    /// The contents beside the text.
    pub(super) fn render_contents_rail(&self, send: &Send) -> impl IntoElement {
        let theme = &self.theme;
        let entries = if self.has_contents() { self.contents_entries(send) } else { Vec::new() };
        let title = (!entries.is_empty()).then(|| div().pl(theme.spacing_sm).pb(theme.spacing_xs).child(self.contents_title()));
        div().dev_id(dev_ids::DOCS_CONTENTS).role(Role::Navigation).flex_none().w(theme.docs_toc_width).h_full().child(
            div().id(RAIL_ID).size_full().overflow_y_scroll().pt(theme.spacing_2xl).pb(theme.spacing_xl).pr(theme.spacing_sm).flex().flex_col().children(title).children(entries),
        )
    }

    /// The contents under the title, folded until asked for.
    pub(super) fn render_contents_inline(&self, send: &Send) -> Div {
        if !self.has_contents() {
            return div();
        }
        let theme = &self.theme;
        let icon = if self.contents_open { LucideIcon::ChevronDown } else { LucideIcon::ChevronRight };
        let head = div().id(dev_ids::DOCS_CONTENTS_FOLD).aria_expanded(self.contents_open).flex().items_center().gap(theme.spacing_xs).p(theme.spacing_sm).rounded(theme.radius_sm).child(Icon::new(icon).size(theme.icon_size_sm).text_color(theme.text_muted)).child(self.contents_title());
        let entries = if self.contents_open { self.contents_entries(send) } else { Vec::new() };
        div().pb(theme.spacing_lg).child(
            div().w_full().rounded(theme.radius_md).border(theme.border_width_hairline).border_color(theme.border_subtle).bg(theme.bg_card).flex().flex_col().child(observed(sending(head, DocsAction::Contents, send, theme))).children(entries),
        )
    }
}
