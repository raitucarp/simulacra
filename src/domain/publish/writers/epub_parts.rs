//! The EPUB's documents: the package (OPF), the navigation, the cover page and the generated
//! cover picture, and the XHTML around each page.

use super::super::book::Book;
use super::common::{heading, language};
use crate::domain::publish::inline::escape;

/// One file of the package's manifest: id, path inside `OEBPS/`, media type and properties.
pub(super) struct Item {
    pub id: String,
    pub href: String,
    pub media_type: String,
    pub properties: &'static str,
}

/// An XHTML document around `body`.
pub(super) fn xhtml(book: &Book, title: &str, css: &str, body: &str) -> String {
    let lang = escape(language(book));
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" lang=\"{lang}\" xml:lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\" />\n<title>{}</title>\n<link rel=\"stylesheet\" type=\"text/css\" href=\"{css}\" />\n</head>\n<body>\n{body}</body>\n</html>\n",
        escape(title)
    )
}

/// The package document: metadata, manifest and spine (`spine`: the ids read in order).
pub(super) fn opf(book: &Book, items: &[Item], spine: &[String]) -> String {
    let meta = &book.meta;
    let optional = |tag: &str, text: &str| if text.is_empty() { String::new() } else { format!("<dc:{tag}>{}</dc:{tag}>\n", escape(text)) };
    let manifest: String = items.iter().map(|item| {
        let properties = if item.properties.is_empty() { String::new() } else { format!(" properties=\"{}\"", item.properties) };
        format!("<item id=\"{}\" href=\"{}\" media-type=\"{}\"{properties} />\n", item.id, escape(&item.href), item.media_type)
    }).collect();
    let spine: String = spine.iter().map(|id| format!("<itemref idref=\"{id}\" />\n")).collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"pub-id\" xml:lang=\"{lang}\">\n<metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n<dc:identifier id=\"pub-id\">urn:simulacra:{id}</dc:identifier>\n<dc:title>{title}</dc:title>\n<dc:language>{lang}</dc:language>\n{creator}{rights}<meta property=\"dcterms:modified\">{modified}</meta>\n<meta name=\"cover\" content=\"cover-image\" />\n</metadata>\n<manifest>\n{manifest}</manifest>\n<spine>\n{spine}</spine>\n</package>\n",
        lang = escape(language(book)),
        id = escape(&book.id),
        title = escape(&meta.title),
        creator = optional("creator", &meta.author),
        rights = optional("rights", &meta.licence),
        modified = book.at.strftime("%Y-%m-%dT%H:%M:%SZ"),
    )
}

/// The navigation document: the contents, each heading linked to its page.
pub(super) fn nav(book: &Book, page_of: &dyn Fn(usize) -> Option<String>) -> String {
    let items: String = book.contents().filter_map(|(at, piece)| page_of(at).map(|href| format!("<li><a href=\"{}\">{}</a></li>\n", escape(&href), escape(&heading(piece))))).collect();
    let body = format!("<nav epub:type=\"toc\" id=\"toc\">\n<h1>{}</h1>\n<ol>\n{items}</ol>\n</nav>\n", escape(&book.meta.title));
    xhtml(book, &book.meta.title, "style.css", &body)
}

/// The cover page, showing the cover picture `href`.
pub(super) fn cover_page(book: &Book, href: &str) -> String {
    let body = format!("<section epub:type=\"cover\" class=\"cover\"><img src=\"{}\" alt=\"{}\" /></section>\n", escape(href), escape(&book.meta.title));
    xhtml(book, &book.meta.title, "style.css", &body)
}

/// Splits `text` into lines of at most `width` characters, at spaces.
fn lines(text: &str, width: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match out.last_mut() {
            Some(line) if line.chars().count() + word.chars().count() < width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => out.push(word.to_string()),
        }
    }
    out
}

/// A cover picture drawn from the title, subtitle and author in the template's accent.
pub(super) fn cover_svg(book: &Book) -> String {
    let (meta, accent) = (&book.meta, book.template.style().accent);
    let text = |y: usize, size: usize, line: &str| format!("<text x=\"60\" y=\"{y}\" font-size=\"{size}\" fill=\"#ffffff\">{}</text>\n", escape(line));
    let title: String = lines(&meta.title, 18).iter().enumerate().map(|(n, line)| text(260 + n * 64, 52, line)).collect();
    let below = 260 + lines(&meta.title, 18).len() * 64;
    let subtitle: String = lines(&meta.subtitle, 30).iter().enumerate().map(|(n, line)| text(below + 20 + n * 36, 28, line)).collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"600\" height=\"900\" viewBox=\"0 0 600 900\" font-family=\"Georgia, serif\">\n<rect width=\"600\" height=\"900\" fill=\"{accent}\" />\n<rect x=\"40\" y=\"40\" width=\"520\" height=\"820\" fill=\"none\" stroke=\"#ffffff\" stroke-width=\"3\" />\n{title}{subtitle}{}</svg>\n",
        text(800, 30, &meta.author)
    )
}
