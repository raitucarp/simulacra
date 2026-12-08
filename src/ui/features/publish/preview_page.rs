//! A piece of the book as the preview draws it: its heading (sized by depth), byline and
//! date when the template shows them, its blocks and its footnotes.

use crate::domain::publish::inline::plain;
use crate::domain::publish::{Block, Book, Piece, PieceKind};
use crate::theme::ThemeTokens;
use gpui_kit::*;
use rust_i18n::t;

fn heading_size(depth: u8, theme: &ThemeTokens) -> Pixels {
    match depth {
        0 => theme.font_size_lg,
        1 => theme.font_size_md,
        _ => theme.font_size_sm,
    }
}

fn block(item: &Block, theme: &ThemeTokens) -> AnyElement {
    let text = |words: &str| div().text_size(theme.font_size_xs).text_color(theme.text_primary).child(plain(words));
    match item {
        Block::Paragraph(words) => text(words).into_any_element(),
        Block::Heading(words) => text(words).font_weight(FontWeight::SEMIBOLD).into_any_element(),
        Block::Quote { text: words, by } => {
            let by = by.as_ref().map(|by| div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(format!("— {by}")));
            div().pl(theme.spacing_sm).border_l(theme.border_width_hairline).border_color(theme.accent_brand).flex().flex_col().child(text(words).italic()).children(by).into_any_element()
        }
        Block::List { ordered, items } => div().flex().flex_col().children(items.iter().enumerate().map(|(n, words)| text(&if *ordered { format!("{}. {words}", n + 1) } else { format!("• {words}") }))).into_any_element(),
        Block::Code { text: code, .. } => div().p(theme.spacing_xs).rounded(theme.radius_sm).bg(theme.bg_code).font_family(theme.font_family_mono.clone()).text_size(theme.font_size_2xs).text_color(theme.text_primary).child(code.clone()).into_any_element(),
        Block::Image { src, alt } => div().flex().flex_col().gap(theme.spacing_3xs).child(img(std::path::PathBuf::from(src)).max_w(theme.publish_card_art_width).rounded(theme.radius_sm)).child(div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(alt.clone())).into_any_element(),
        Block::Embed { url } => div().px(theme.spacing_sm).py(theme.spacing_xs).rounded(theme.radius_sm).border(theme.border_width_hairline).border_color(theme.border_subtle).text_size(theme.font_size_2xs).text_color(theme.link_text).truncate().child(url.clone()).into_any_element(),
    }
}

fn byline(piece: &Piece, book: &Book, theme: &ThemeTokens) -> Option<Div> {
    let style = book.template.style();
    let mut parts = Vec::new();
    if style.bylines && !piece.author.is_empty() {
        parts.push(piece.author.clone());
    }
    if let Some(at) = piece.at.filter(|_| style.dates) {
        parts.push(crate::ui::format::date_time(at));
    }
    (!parts.is_empty()).then(|| div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(parts.join(" · ")))
}

fn footnotes(piece: &Piece, theme: &ThemeTokens) -> Option<Div> {
    (!piece.notes.is_empty()).then(|| {
        let notes = piece.notes.iter().map(|note| div().text_size(theme.font_size_2xs).text_color(theme.text_secondary).child(t!("publish.preview.footnote", n = note.number, quote = note.quote, text = note.text, author = note.author).to_string()));
        div().pt(theme.spacing_xs).border_t(theme.border_width_hairline).border_color(theme.border_subtle).flex().flex_col().gap(theme.spacing_3xs).children(notes)
    })
}

/// One piece of `book`.
pub(super) fn piece(piece: &Piece, book: &Book, theme: &ThemeTokens) -> Div {
    if piece.kind == PieceKind::Separator {
        return div().w_full().flex().justify_center().text_color(theme.text_muted).child("⁂");
    }
    let number = piece.number.as_ref().map(|n| format!("{n} ")).unwrap_or_default();
    let title = div().text_size(heading_size(piece.depth, theme)).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(format!("{number}{}", piece.title));
    let blocks = crate::domain::publish::writers::body(piece).iter().map(|b| block(b, theme));
    let column = div().flex().flex_col().gap(theme.spacing_xs);
    let column = if piece.role.is_heading() { column.child(title).children(byline(piece, book, theme)) } else { column.italic() };
    column.children(blocks).children(footnotes(piece, theme))
}
