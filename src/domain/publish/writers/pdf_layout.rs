//! The book as lines for the PDF: a title page, the contents (when the template has them),
//! then each piece with its heading, blocks and footnotes. Parts start a new page.

use super::super::blocks::Block;
use super::super::book::{Book, Piece, PieceKind};
use super::super::inline::plain;
use super::super::spec::EntryRole;
use super::common::{body, day, heading, note_line, shows_title};
use super::pdf_text::{wrap, Face};

/// The room for a line of text on an A5 page between the margins, in points.
pub(super) const ROOM: f32 = 320.0;

/// One line, or a page break.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Line {
    Text { face: Face, size: f32, indent: f32, gap: f32, text: String },
    Break,
}

/// Lines of `text` wrapped, the first after `gap` points of space.
fn para(out: &mut Vec<Line>, text: &str, face: Face, size: f32, indent: f32, gap: f32) {
    for (n, line) in wrap(text, face, size, ROOM - indent).into_iter().enumerate() {
        out.push(Line::Text { face, size, indent, gap: if n == 0 { gap } else { 0.0 }, text: line });
    }
}

fn block(out: &mut Vec<Line>, block: &Block) {
    match block {
        Block::Paragraph(text) => para(out, &plain(text), Face::Regular, 10.5, 0.0, 6.0),
        Block::Heading(text) => para(out, &plain(text), Face::Bold, 11.5, 0.0, 8.0),
        Block::Quote { text, by } => {
            para(out, &plain(text), Face::Italic, 10.0, 18.0, 6.0);
            if let Some(by) = by {
                para(out, &format!("— {by}"), Face::Regular, 9.0, 18.0, 2.0);
            }
        }
        Block::List { ordered, items } => {
            for (n, item) in items.iter().enumerate() {
                let mark = if *ordered { format!("{}. ", n + 1) } else { "• ".to_string() };
                para(out, &format!("{mark}{}", plain(item)), Face::Regular, 10.5, 12.0, if n == 0 { 6.0 } else { 2.0 });
            }
        }
        Block::Code { text, .. } => para(out, text, Face::Mono, 8.5, 6.0, 6.0),
        Block::Image { src, alt } => para(out, &format!("[{}]", if alt.is_empty() { src } else { alt }), Face::Italic, 9.5, 0.0, 6.0),
        Block::Embed { url } => para(out, url, Face::Italic, 9.5, 0.0, 6.0),
    }
}

fn title(out: &mut Vec<Line>, piece: &Piece, book: &Book) {
    let size = [18.0, 15.0, 12.5][usize::from(piece.depth).min(2)];
    para(out, &heading(piece), Face::Bold, size, 0.0, 18.0);
    let style = book.template.style();
    let author = Some(piece.author.clone()).filter(|a| style.bylines && !a.is_empty());
    let line: Vec<String> = author.into_iter().chain(piece.at.filter(|_| style.dates).map(day)).collect();
    if !line.is_empty() {
        para(out, &line.join(" · "), Face::Italic, 9.5, 0.0, 2.0);
    }
}

fn piece(out: &mut Vec<Line>, piece: &Piece, book: &Book) {
    if piece.kind == PieceKind::Separator {
        return para(out, "*   *   *", Face::Regular, 10.5, ROOM / 2.0 - 20.0, 12.0);
    }
    if piece.role == EntryRole::Part && piece.kind == PieceKind::Post {
        out.push(Line::Break);
    }
    if shows_title(piece) {
        title(out, piece, book);
    }
    for item in body(piece) {
        block(out, item);
    }
    for note in &piece.notes {
        para(out, &format!("[{}] {}", note.number, note_line(&note.quote, &note.text, &note.author)), Face::Regular, 8.5, 0.0, 4.0);
    }
}

/// Every line of `book`.
pub(super) fn lines(book: &Book) -> Vec<Line> {
    let meta = &book.meta;
    let mut out = Vec::new();
    para(&mut out, &meta.title, Face::Bold, 24.0, 0.0, 120.0);
    for (text, face, size) in [(&meta.subtitle, Face::Italic, 14.0), (&meta.author, Face::Regular, 12.0), (&meta.licence, Face::Regular, 9.0)] {
        if !text.is_empty() {
            para(&mut out, text, face, size, 0.0, 14.0);
        }
    }
    para(&mut out, &format!("v{} · {}", book.version, day(book.at)), Face::Regular, 9.0, 0.0, 14.0);
    out.push(Line::Break);
    if book.template.style().contents {
        para(&mut out, &meta.title, Face::Bold, 16.0, 0.0, 0.0);
        for (_, item) in book.contents() {
            para(&mut out, &heading(item), Face::Regular, 10.5, f32::from(item.depth) * 14.0, 4.0);
        }
        out.push(Line::Break);
    }
    book.pieces.iter().for_each(|p| piece(&mut out, p, book));
    out
}
