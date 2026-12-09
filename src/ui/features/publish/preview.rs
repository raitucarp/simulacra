//! The live Preview: the book in the chosen template, as printed pages, an e-reader screen or
//! a web page (tabs). It follows every change to the chain.

use super::preview_page::piece;
use super::{send, ArrangeView, PreviewTab, PublishAction, PublishEvent};
use crate::domain::publish::{Book, PieceKind};
use crate::theme::ThemeTokens;
use crate::ui::components::observed;
use crate::ui::components::segmented::{segment_pill, segmented_track, Segment};
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use gpui_kit::*;

fn tabs(view: &ArrangeView<'_>, on_event: &PublishAction, theme: &ThemeTokens) -> Div {
    let pills = PreviewTab::ALL.map(|tab| {
        let label = tr(&format!("publish.preview.{}", tab.key()));
        let icon = match tab {
            PreviewTab::Print => LucideIcon::FileText,
            PreviewTab::Ebook => LucideIcon::BookOpen,
            PreviewTab::Web => LucideIcon::AppWindow,
        };
        let segment = Segment { id: dev_ids::item(dev_ids::PUBLISH_PREVIEW_TAB, tab.key()), icon, label: label.clone(), active: view.tab == tab, active_icon_color: theme.accent_brand };
        observed(segment_pill(segment, theme, send(on_event, PublishEvent::Tab(tab))).role(Role::Tab).aria_selected(view.tab == tab).aria_label(label))
    });
    segmented_track(theme).flex().children(pills)
}

fn title_block(book: &Book, theme: &ThemeTokens) -> Div {
    let title = div().text_size(theme.font_size_xl).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(book.meta.title.clone());
    let subtitle = (!book.meta.subtitle.is_empty()).then(|| div().text_size(theme.font_size_sm).text_color(theme.text_secondary).child(book.meta.subtitle.clone()));
    let author = (!book.meta.author.is_empty()).then(|| div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(book.meta.author.clone()));
    div().w_full().py(theme.spacing_md).flex().flex_col().items_center().gap(theme.spacing_2xs).child(title).children(subtitle).children(author)
}

fn contents(book: &Book, theme: &ThemeTokens) -> Option<Div> {
    let style = book.template.style();
    let lines: Vec<Div> = book.contents().map(|(_, p)| div().pl(theme.publish_indent * f32::from(p.depth)).text_size(theme.font_size_2xs).text_color(theme.text_secondary).child(format!("{}{}", p.number.as_ref().map(|n| format!("{n} ")).unwrap_or_default(), p.title))).collect();
    (style.contents && !lines.is_empty()).then(|| div().flex().flex_col().gap(theme.spacing_3xs).child(div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(tr("publish.preview.contents"))).children(lines))
}

/// A page-like sheet: paper for print, a screen for ebooks, a window for the web.
fn sheet(tab: PreviewTab, book: &Book, theme: &ThemeTokens) -> Div {
    let font = if book.template.style().serif { theme.font_family_body.clone() } else { theme.font_family_ui.clone() };
    let pieces = book.pieces.iter().map(|p| piece(p, book, theme));
    let page = div().w_full().min_h(theme.publish_page_min_height).p(theme.card_padding).bg(theme.bg_card).font_family(font).flex().flex_col().gap(theme.spacing_md).child(title_block(book, theme)).children(contents(book, theme)).children(pieces);
    match tab {
        PreviewTab::Print => page.rounded(theme.radius_xs).shadow_md().border(theme.border_width_hairline).border_color(theme.border_subtle),
        PreviewTab::Ebook => div().w_full().p(theme.spacing_sm).rounded(theme.radius_xl).bg(theme.border_strong).child(page.rounded(theme.radius_sm)),
        PreviewTab::Web => {
            let bar = div().w_full().px(theme.spacing_sm).py(theme.spacing_2xs).bg(theme.bg_elevated).text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr("publish.preview.address"));
            div().w_full().rounded(theme.radius_md).overflow_hidden().border(theme.border_width_hairline).border_color(theme.border_subtle).child(bar).child(page)
        }
    }
}

/// The Preview pane.
pub(super) fn render_preview(view: &ArrangeView<'_>, on_event: &PublishAction, theme: &ThemeTokens) -> impl IntoElement {
    let empty = view.book.pieces.iter().all(|p| p.kind == PieceKind::Separator);
    let body = if empty { div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(tr("publish.preview.empty")) } else { sheet(view.tab, &view.book, theme) };
    let scroll = div().id(dev_ids::PUBLISH_PREVIEW).flex_1().min_h_0().overflow_y_scroll().p(theme.spacing_sm).bg(theme.bg_callout).child(body);
    div().size_full().p(theme.spacing_sm).flex().flex_col().gap(theme.spacing_sm).child(tabs(view, on_event, theme)).child(observed(scroll)) // the developer API crops to the preview
}
