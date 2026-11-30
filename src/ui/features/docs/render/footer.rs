//! The end of a page: the pages before and after it in reading order.

use crate::docs::{library, PageMeta};
use crate::theme::ThemeTokens;
use crate::ui::components::observed;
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

/// The card of a neighbouring page.
fn neighbour(page: &PageMeta, next: bool, send: &Send, theme: &ThemeTokens) -> Stateful<Div> {
    let (id, label, icon) = match next {
        true => (dev_ids::DOCS_NEXT, t!("docs.next"), LucideIcon::ArrowRight),
        false => (dev_ids::DOCS_PREVIOUS, t!("docs.previous"), LucideIcon::ArrowLeft),
    };
    let open = DocsAction::Open { slug: page.slug.clone(), anchor: None };
    let (click, key, on_key, hover_bg) = (send.clone(), send.clone(), open.clone(), theme.hover_bg);
    let icon = Icon::new(icon).flex_none().size(theme.icon_size_md).text_color(theme.text_muted);
    let label = div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(label.to_string());
    let title = div().text_size(theme.font_size_base).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(page.title.clone());
    let text = div().flex_1().min_w_0().flex().flex_col().when(next, |text| text.items_end().text_right()).child(label).child(title);
    div()
        .id(id)
        .role(Role::Link)
        .flex_1()
        .min_w_0()
        .p(theme.card_padding)
        .flex()
        .items_center()
        .gap(theme.spacing_sm)
        .when(next, |card| card.flex_row_reverse())
        .rounded(theme.radius_md)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_bg))
        .keyboard_stop(theme, Rc::new(move |window, cx| key(on_key.clone(), window, cx)))
        .on_click(move |_, window, cx| click(open.clone(), window, cx))
        .child(icon)
        .child(text)
}

impl DocsPanel {
    pub(super) fn render_footer(&self, send: &Send) -> Div {
        let theme = &self.theme;
        let (before, after) = library().neighbours(self.history.current().unwrap_or_default());
        let card = |page: Option<&PageMeta>, next: bool| page.map(|page| observed(neighbour(page, next, send, theme)));
        div()
            .pt(theme.spacing_2xl)
            .pb(theme.spacing_2xl)
            .flex()
            .gap(theme.spacing_md)
            .border_t(theme.border_width_hairline)
            .border_color(theme.border_subtle)
            .children(card(before, false))
            .children(card(after, true))
    }
}
