//! The search results: the section found, where it is and the passage that matched.

use crate::docs::library;
use crate::docs::search::{DocsHit, Snippet};
use crate::theme::ThemeTokens;
use crate::ui::components::{art_state, observed, ArtState, DevId};
use crate::ui::dev_ids;
use crate::ui::features::docs::actions::{DocsAction, Send};
use crate::ui::features::docs::panel::DocsPanel;
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;

const PATH_SEPARATOR: &str = " › ";

/// The passage with its matched words marked.
fn passage(snippet: &Snippet, theme: &ThemeTokens) -> StyledText {
    let mark = HighlightStyle { color: Some(theme.text_primary.into()), background_color: Some(theme.selection.into()), ..HighlightStyle::default() };
    StyledText::new(snippet.text.clone()).with_highlights(snippet.marks.iter().map(|range| (range.clone(), mark)))
}

/// The folders around the page, then the page when the result is one of its sections.
fn path_of(hit: &DocsHit) -> String {
    let folders = library().breadcrumbs(&hit.slug).into_iter().map(|(_, title)| title);
    folders.chain(hit.heading.is_some().then(|| hit.page_title.clone())).collect::<Vec<_>>().join(PATH_SEPARATOR)
}

fn result(at: usize, hit: &DocsHit, selected: bool, send: &Send, theme: &ThemeTokens) -> Stateful<Div> {
    let (send, hover_bg) = (send.clone(), theme.hover_bg);
    let path = path_of(hit);
    let title = hit.heading.clone().unwrap_or_else(|| hit.page_title.clone());
    let path = (!path.is_empty()).then(|| div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(path));
    div()
        .id(dev_ids::item(dev_ids::DOCS_RESULT, &at.to_string()))
        .role(Role::Link)
        .aria_selected(selected)
        .w_full()
        .p(theme.spacing_sm_plus)
        .flex()
        .flex_col()
        .gap(theme.spacing_2xs)
        .rounded(theme.radius_md)
        .cursor_pointer()
        .border(theme.border_width_hairline)
        .border_color(if selected { theme.accent_brand_border } else { theme.border_subtle })
        .when(selected, |card| card.bg(theme.accent_brand_subtle))
        .hover(move |style| style.bg(hover_bg))
        .on_click(move |_, window, cx| send(DocsAction::Result(at), window, cx))
        .children(path)
        .child(div().text_size(theme.font_size_base).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(title))
        .when(!hit.snippet.text.is_empty(), |card| card.child(div().text_size(theme.font_size_sm).line_height(relative(theme.line_height_body)).text_color(theme.text_secondary).child(passage(&hit.snippet, theme))))
}

impl DocsPanel {
    pub(super) fn render_results(&self, send: &Send) -> impl IntoElement {
        let theme = &self.theme;
        let hits = &self.search.hits;
        let count = div().text_size(theme.font_size_sm).text_color(theme.text_muted).child(crate::i18n::t_count("search.page.count", hits.len()));
        let empty = hits.is_empty().then(|| {
            let art = Illustration::empty(EmptyKey::NoResults).width(theme.art_empty_width);
            let state = ArtState::titled(art, t!("docs.search.empty_title").to_string(), t!("docs.search.empty_hint").to_string());
            div().py(theme.section_gap).flex().justify_center().child(art_state(state, theme))
        });
        let rows = hits.iter().enumerate().map(|(at, hit)| observed(result(at, hit, at == self.search.selected, send, theme)));
        let column = div().w_full().max_w(self.measure()).flex().flex_col().gap(theme.spacing_sm).children((!hits.is_empty()).then_some(count)).children(rows).children(empty);
        div().dev_id(dev_ids::DOCS_RESULTS).size_full().overflow_y_scroll().p(theme.panel_padding).flex().justify_center().items_start().child(column)
    }
}
