//! The site's Atom feed: one entry per post, newest last as in the book.

use super::super::book::{Book, PieceKind};
use super::html_parts::piece;
use crate::domain::publish::inline::escape;

fn tag(name: &str, text: &str) -> String {
    format!("<{name}>{}</{name}>\n", escape(text))
}

fn author(name: &str) -> String {
    format!("<author><name>{}</name></author>\n", escape(name))
}

/// The feed of `book`; `pages` are its pages and their file stems.
pub(super) fn feed(book: &Book, pages: &[(usize, String)]) -> String {
    let style = book.template.style();
    let id = format!("urn:simulacra:{}", book.id);
    let entry = |(at, stem): &(usize, String)| {
        let item = &book.pieces[*at];
        let post = item.post.as_ref().filter(|_| item.kind == PieceKind::Post)?;
        let who = if item.author.is_empty() { &book.meta.author } else { &item.author };
        let by = if who.is_empty() { String::new() } else { author(who) };
        let html = piece(item, *at, style, &|src| Some(src.to_string()));
        Some(format!(
            "<entry>\n{}{}{}{by}<link href=\"entries/{stem}.html\" />\n<content type=\"html\">{}</content>\n</entry>\n",
            tag("id", &format!("{id}:{}", post.0)),
            tag("title", &item.title),
            tag("updated", &item.at.unwrap_or(book.at).to_string()),
            escape(&html)
        ))
    };
    let entries: String = pages.iter().filter_map(entry).collect();
    let fallback = if book.meta.author.is_empty() { &book.meta.title } else { &book.meta.author };
    let subtitle = if book.meta.subtitle.is_empty() { String::new() } else { tag("subtitle", &book.meta.subtitle) };
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n{}{}{subtitle}{}{}<link rel=\"alternate\" href=\"index.html\" />\n{entries}</feed>\n",
        tag("id", &id),
        tag("title", &book.meta.title),
        tag("updated", &book.at.to_string()),
        author(fallback)
    )
}
