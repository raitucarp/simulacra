//! A static site: `index.html` with the contents, one page per entry under `entries/` with
//! links to the pages before and after, a shared `style.css`, the pictures under `media/` and
//! an Atom feed, `feed.xml`.

use super::super::book::Book;
use super::common::{is_url, pages, pictures};
use super::css::stylesheet;
use super::feed::feed;
use super::html::page;
use super::html_parts::{footer, piece, title_page};
use super::{PubBody, PubFile};
use crate::domain::publish::inline::escape;
use std::path::PathBuf;

const FEED: &str = "feed.xml";

fn head(up: &str) -> String {
    format!("<link rel=\"stylesheet\" href=\"{up}style.css\" />\n<link rel=\"alternate\" type=\"application/atom+xml\" href=\"{up}{FEED}\" />\n")
}

fn index(book: &Book, pages: &[(usize, String)]) -> PubFile {
    let link = |(at, stem): &(usize, String)| {
        let piece = &book.pieces[*at];
        let title = super::common::heading(piece);
        format!("<li class=\"depth-{}\"><a href=\"entries/{stem}.html\">{}</a></li>\n", piece.depth, escape(&title))
    };
    let list: String = pages.iter().map(link).collect();
    let main = format!("{}<nav class=\"contents\">\n<ol>\n{list}</ol>\n</nav>\n{}", title_page(book), footer(book));
    PubFile::text("index.html", page(book, &book.meta.title, &head(""), &main))
}

fn pager(book: &Book, pages: &[(usize, String)], n: usize) -> String {
    let link = |rel: &str, found: Option<&(usize, String)>, arrow: (&str, &str)| {
        found.map(|(at, stem)| format!("<a rel=\"{rel}\" href=\"{stem}.html\">{}{}{}</a>", arrow.0, escape(&book.pieces[*at].title), arrow.1)).unwrap_or_else(|| "<span></span>".to_string())
    };
    let before = n.checked_sub(1).and_then(|b| pages.get(b));
    format!("<nav class=\"pager\">{}{}</nav>\n", link("prev", before, ("← ", "")), link("next", pages.get(n + 1), ("", " →")))
}

fn entry(book: &Book, pages: &[(usize, String)], n: usize, media: &dyn Fn(&str) -> Option<String>) -> PubFile {
    let (at, stem) = &pages[n];
    let item = &book.pieces[*at];
    let style = book.template.style();
    let home = format!("<p class=\"home\"><a href=\"../index.html\">{}</a></p>\n", escape(&book.meta.title));
    let main = format!("{home}<main>\n{}</main>\n{}{}", piece(item, *at, style, media), pager(book, pages, n), footer(book));
    PubFile::text(format!("entries/{stem}.html"), page(book, &item.title, &head("../"), &main))
}

/// The site's files.
pub(super) fn site(book: &Book) -> Vec<PubFile> {
    let pages = pages(book);
    let pictures = pictures(book);
    let media = |src: &str| if is_url(src) { Some(src.to_string()) } else { pictures.iter().find(|(path, _)| path == src).map(|(_, name)| format!("../media/{name}")) };
    let mut files = vec![index(book, &pages), PubFile::text("style.css", stylesheet(book.template.style()))];
    files.extend((0..pages.len()).map(|n| entry(book, &pages, n, &media)));
    files.push(PubFile::text(FEED, feed(book, &pages)));
    files.extend(pictures.iter().map(|(src, name)| PubFile { path: format!("media/{name}"), body: PubBody::Copy(PathBuf::from(src)) }));
    files
}
