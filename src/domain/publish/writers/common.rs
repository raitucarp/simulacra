//! What every writer shares: file names, dates, which pieces are pages, the blocks under a
//! piece's title and blocks as plain text.

use super::super::blocks::Block;
use super::super::book::{Book, Piece, PieceKind};
use super::super::inline::plain;
use super::super::spec::EntryRole;
use crate::domain::data::export::slug;
use jiff::Timestamp;

/// The file name (without extension) a book is written under.
pub(super) fn base_name(book: &Book) -> String {
    slug(&book.meta.title)
}

/// `at` as a day, `2026-12-06`.
pub(super) fn day(at: Timestamp) -> String {
    at.strftime("%Y-%m-%d").to_string()
}

/// The book's language (English when none is set).
pub(super) fn language(book: &Book) -> &str {
    if book.meta.language.trim().is_empty() { "en" } else { book.meta.language.trim() }
}

/// Whether a piece is a page of its own in a folder (separators are not).
pub(super) fn is_page(piece: &Piece) -> bool {
    piece.kind != PieceKind::Separator
}

/// The pages of a book: each with its place in the book and its file stem, `03-a-title`.
pub(super) fn pages(book: &Book) -> Vec<(usize, String)> {
    let stem = |n: usize, piece: &Piece| format!("{:02}-{}", n + 1, slug(&piece.title));
    book.pieces.iter().enumerate().filter(|(_, piece)| is_page(piece)).enumerate().map(|(n, (at, piece))| (at, stem(n, piece))).collect()
}

/// Whether a piece shows its title as a heading: posts that are not epigraphs or interludes,
/// and notes standing as a part, chapter or section.
pub(super) fn shows_title(piece: &Piece) -> bool {
    match piece.kind {
        PieceKind::Post => !matches!(piece.role, EntryRole::Epigraph | EntryRole::Interlude),
        PieceKind::Note => piece.role.is_heading(),
        PieceKind::Separator => false,
    }
}

/// The heading of a piece: its outline number, then its title.
pub(super) fn heading(piece: &Piece) -> String {
    match &piece.number {
        Some(number) => format!("{number} {}", piece.title),
        None => piece.title.clone(),
    }
}

/// The blocks shown under a piece's heading: the first is left out when it only repeats the
/// title.
pub fn body(piece: &Piece) -> &[Block] {
    let repeats = |block: &Block| match block {
        Block::Heading(text) => text.trim() == piece.title,
        Block::Paragraph(text) => !text.contains('\n') && plain(text.trim().trim_start_matches('#').trim()) == plain(&piece.title),
        _ => false,
    };
    match piece.blocks.first() {
        Some(first) if shows_title(piece) && repeats(first) => &piece.blocks[1..],
        _ => &piece.blocks,
    }
}

/// The name of a picture file: the last part of its path.
pub(super) fn file_name(src: &str) -> String {
    src.rsplit(['/', '\\']).next().filter(|name| !name.is_empty()).unwrap_or("picture").to_string()
}

/// Whether `src` is on the web rather than a local file.
pub(super) fn is_url(src: &str) -> bool {
    src.starts_with("http://") || src.starts_with("https://")
}

/// The local pictures of a book, each once, with the name it takes in a `media/` folder.
pub(super) fn pictures(book: &Book) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for piece in &book.pieces {
        for block in &piece.blocks {
            if let Block::Image { src, .. } = block {
                if !is_url(src) && !found.iter().any(|(seen, _)| seen == src) {
                    let name = format!("{:02}-{}", found.len() + 1, file_name(src));
                    found.push((src.clone(), name));
                }
            }
        }
    }
    found
}

/// A block as plain text.
pub(super) fn block_plain(block: &Block) -> String {
    match block {
        Block::Paragraph(text) | Block::Heading(text) => plain(text),
        Block::Quote { text, by } => format!("{}{}", plain(text), by.as_ref().map(|by| format!(" — {by}")).unwrap_or_default()),
        Block::List { ordered, items } => items.iter().enumerate().map(|(n, item)| if *ordered { format!("{}. {}", n + 1, plain(item)) } else { format!("- {}", plain(item)) }).collect::<Vec<_>>().join("\n"),
        Block::Code { text, .. } => text.clone(),
        Block::Image { src, alt } => if alt.is_empty() { src.clone() } else { alt.clone() },
        Block::Embed { url } => url.clone(),
    }
}

/// A footnote as one line: “quote” — text (author).
pub(super) fn note_line(quote: &str, text: &str, author: &str) -> String {
    let by = if author.is_empty() { String::new() } else { format!(" ({author})") };
    format!("“{quote}” — {}{by}", plain(text))
}
