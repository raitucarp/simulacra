//! Markdown: one file, or a folder with an index and a file per entry. Post text is kept
//! verbatim, so its marks and `[[wikilinks]]` survive; margin replies become footnotes.

use super::super::blocks::Block;
use super::super::book::{Book, Footnote, Piece, PieceKind};
use super::super::template::Style;
use super::common::{base_name, body, day, heading, pages, shows_title};
use super::PubFile;
use serde_json::Value;

fn front_matter(book: &Book) -> String {
    let meta = &book.meta;
    let fields = [("title", &meta.title), ("subtitle", &meta.subtitle), ("author", &meta.author), ("language", &meta.language), ("licence", &meta.licence)];
    let lines: String = fields.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!("{k}: {}\n", Value::from(v.as_str()))).collect();
    format!("---\n{lines}version: {}\ntemplate: {}\n---\n\n", Value::from(book.version.to_string()), Value::from(book.template.key()))
}

fn quoted(text: &str) -> String {
    text.lines().map(|line| if line.is_empty() { ">".to_string() } else { format!("> {line}") }).collect::<Vec<_>>().join("\n")
}

/// One block; `level` is the heading level of headings inside a post.
fn block(block: &Block, level: usize) -> String {
    match block {
        Block::Paragraph(text) => text.clone(),
        Block::Heading(text) => format!("{} {text}", "#".repeat(level)),
        Block::Quote { text, by } => format!("{}{}", quoted(text), by.as_ref().map(|by| format!("\n>\n> — {by}")).unwrap_or_default()),
        Block::List { ordered, items } => items.iter().enumerate().map(|(n, item)| if *ordered { format!("{}. {item}", n + 1) } else { format!("- {item}") }).collect::<Vec<_>>().join("\n"),
        Block::Code { lang, text } => format!("```{lang}\n{text}\n```"),
        Block::Image { src, alt } => format!("![{alt}]({src})"),
        Block::Embed { url } => format!("<{url}>"),
    }
}

/// Puts a reference to each footnote after the first words it answers; the ones whose words
/// are not found get their references on a line of their own.
fn with_refs(mut blocks: Vec<String>, notes: &[Footnote]) -> Vec<String> {
    let mut loose = Vec::new();
    for note in notes {
        let reference = format!("[^{}]", note.number);
        let found = blocks.iter_mut().find_map(|text| text.find(&note.quote).filter(|_| !note.quote.is_empty()).map(|at| (text, at + note.quote.len())));
        match found {
            Some((text, end)) => text.insert_str(end, &reference),
            None => loose.push(reference),
        }
    }
    blocks.extend((!loose.is_empty()).then(|| loose.join(" ")));
    blocks
}

fn note(note: &Footnote) -> String {
    format!("[^{}]: {}", note.number, super::common::note_line(&note.quote, &note.text, &note.author))
}

/// One piece as Markdown, ending in a blank line.
fn piece(piece: &Piece, style: Style) -> String {
    let level = usize::from(piece.depth) + 2;
    let mut parts = Vec::new();
    if piece.kind == PieceKind::Separator {
        return "***\n\n".to_string();
    }
    if shows_title(piece) {
        parts.push(format!("{} {}", "#".repeat(level), heading(piece)));
        let author = if style.bylines { piece.author.clone() } else { String::new() };
        let date = piece.at.filter(|_| style.dates).map(day).unwrap_or_default();
        let line = [author, date].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
        parts.extend((!line.is_empty()).then(|| format!("*{line}*")));
    }
    let blocks = body(piece).iter().map(|b| block(b, (level + 1).min(6))).collect();
    parts.extend(with_refs(blocks, &piece.notes));
    parts.extend(piece.notes.iter().map(note));
    parts.join("\n\n") + "\n\n"
}

/// The book in one Markdown file.
pub(super) fn markdown(book: &Book) -> PubFile {
    let pieces: String = book.pieces.iter().map(|p| piece(p, book.template.style())).collect();
    let text = format!("{}# {}\n\n{}", front_matter(book), book.meta.title, pieces);
    PubFile::text(format!("{}.md", base_name(book)), text.trim_end().to_string() + "\n")
}

/// The book as a folder: `index.md` linking a file per entry.
pub(super) fn folder(book: &Book) -> Vec<PubFile> {
    let pages = pages(book);
    let links: String = pages.iter().enumerate().map(|(n, (at, stem))| format!("{}. [{}]({stem}.md)\n", n + 1, heading(&book.pieces[*at]))).collect();
    let mut files = vec![PubFile::text("index.md", format!("{}# {}\n\n{links}", front_matter(book), book.meta.title))];
    files.extend(pages.iter().map(|(at, stem)| PubFile::text(format!("{stem}.md"), piece(&book.pieces[*at], book.template.style()).trim_end().to_string() + "\n")));
    files
}
