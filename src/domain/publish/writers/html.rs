//! One self-contained HTML file: the stylesheet inline, pictures linked where they are.

use super::super::book::Book;
use super::common::{base_name, language};
use super::css::stylesheet;
use super::html_parts::{contents, footer, piece, title_page};
use super::PubFile;
use crate::domain::publish::inline::escape;

/// An HTML page around `main`, its stylesheet inline (`css`) or linked (`href`).
pub(super) fn page(book: &Book, title: &str, head: &str, main: &str) -> String {
    format!(
        "<!DOCTYPE html>\n<html lang=\"{}\">\n<head>\n<meta charset=\"utf-8\" />\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n<meta name=\"generator\" content=\"Simulacra\" />\n<title>{}</title>\n{head}</head>\n<body>\n{main}</body>\n</html>\n",
        escape(language(book)),
        escape(title)
    )
}

/// The whole book in one page.
pub(super) fn html(book: &Book) -> PubFile {
    let style = book.template.style();
    let head = format!("<style>\n{}</style>\n", stylesheet(style));
    let list = if style.contents { contents(book, &|at| format!("#piece-{at}")) } else { String::new() };
    let pieces: String = book.pieces.iter().enumerate().map(|(at, p)| piece(p, at, style, &|src| Some(src.to_string()))).collect();
    let main = format!("{}{list}<main>\n{pieces}</main>\n{}", title_page(book), footer(book));
    PubFile::text(format!("{}.html", base_name(book)), page(book, &book.meta.title, &head, &main))
}
