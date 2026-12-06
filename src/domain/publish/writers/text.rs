//! Plain text: the marks taken off, footnotes as `[n]`.

use super::super::book::{Book, Piece, PieceKind};
use super::common::{base_name, block_plain, body, day, heading, note_line, shows_title};
use super::PubFile;

fn underline(text: &str, with: char) -> String {
    format!("{text}\n{}", with.to_string().repeat(text.chars().count().max(3)))
}

fn piece(piece: &Piece, book: &Book) -> String {
    let style = book.template.style();
    if piece.kind == PieceKind::Separator {
        return "* * *".to_string();
    }
    let mut parts = Vec::new();
    if shows_title(piece) {
        parts.push(underline(&heading(piece), if piece.depth == 0 { '=' } else { '-' }));
        let author = Some(piece.author.clone()).filter(|a| style.bylines && !a.is_empty());
        let date = piece.at.filter(|_| style.dates).map(day);
        let line: Vec<String> = author.into_iter().chain(date).collect();
        parts.extend((!line.is_empty()).then(|| line.join(" · ")));
    }
    parts.extend(body(piece).iter().map(block_plain));
    parts.extend(piece.notes.iter().map(|n| format!("[{}] {}", n.number, note_line(&n.quote, &n.text, &n.author))));
    parts.join("\n\n")
}

/// The book as one text file.
pub(super) fn text(book: &Book) -> PubFile {
    let meta = &book.meta;
    let head: Vec<String> = [underline(&meta.title, '#'), meta.subtitle.clone(), meta.author.clone()].into_iter().filter(|s| !s.is_empty()).collect();
    let pieces: Vec<String> = book.pieces.iter().map(|p| piece(p, book)).collect();
    let licence = if meta.licence.is_empty() { String::new() } else { format!("{} · ", meta.licence) };
    let text = format!("{}\n\n\n{}\n\n\n{licence}v{}\n", head.join("\n"), pieces.join("\n\n\n"), book.version);
    PubFile::text(format!("{}.txt", base_name(book)), text)
}
