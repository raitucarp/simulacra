//! EPUB 3: a zip with `mimetype` first and stored, the container, the package, the
//! navigation, a cover and one XHTML page per entry. Pictures are packed when their file can
//! be read; otherwise their words stand in.

use super::super::book::Book;
use super::common::{base_name, file_name, pages};
use super::css::stylesheet;
use super::epub_parts::{cover_page, cover_svg, nav, opf, xhtml, Item};
use super::html_parts::piece;
use super::{PubBody, PubFile};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

const CONTAINER: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n<rootfiles>\n<rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\" />\n</rootfiles>\n</container>\n";

/// The media type of a picture, by its extension (`None`: not one an EPUB carries).
fn media_type(name: &str) -> Option<&'static str> {
    let ext = name.rsplit('.').next()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        _ => return None,
    })
}

fn item(id: impl Into<String>, href: impl Into<String>, media_type: &str, properties: &'static str) -> Item {
    Item { id: id.into(), href: href.into(), media_type: media_type.to_string(), properties }
}

/// The pictures that can be packed: path, name inside `media/`, media type and bytes.
fn pictures(book: &Book) -> Vec<(String, String, &'static str, Vec<u8>)> {
    let found = super::common::pictures(book);
    found.into_iter().filter_map(|(src, name)| Some((src.clone(), name.clone(), media_type(&name)?, std::fs::read(&src).ok()?))).collect()
}

/// The files of the package, under `OEBPS/` unless their path says otherwise.
fn contents(book: &Book) -> (Vec<(String, Vec<u8>)>, Vec<Item>, Vec<String>) {
    let (style, pages, pictures) = (book.template.style(), pages(book), pictures(book));
    let mut files: Vec<(String, Vec<u8>)> = vec![("style.css".into(), stylesheet(style).into_bytes())];
    let mut items = vec![item("nav", "nav.xhtml", "application/xhtml+xml", "nav"), item("css", "style.css", "text/css", ""), item("cover", "cover.xhtml", "application/xhtml+xml", "")];
    let cover = match &book.cover {
        Some(cover) => (file_name(&cover.name), cover.media_type.clone(), cover.bytes.clone()),
        None => ("cover.svg".to_string(), "image/svg+xml".to_string(), cover_svg(book).into_bytes()),
    };
    items.push(item("cover-image", cover.0.clone(), &cover.1, "cover-image"));
    files.push(("cover.xhtml".into(), cover_page(book, &cover.0).into_bytes()));
    files.push((cover.0, cover.2));
    let media = |src: &str| pictures.iter().find(|(path, ..)| path == src).map(|(_, name, ..)| format!("../media/{name}"));
    let page_of = |at: usize| pages.iter().find(|(page, _)| *page == at).map(|(_, stem)| format!("text/{stem}.xhtml"));
    files.push(("nav.xhtml".into(), nav(book, &page_of).into_bytes()));
    let mut spine = vec!["cover".to_string(), "nav".to_string()];
    for (n, (at, stem)) in pages.iter().enumerate() {
        let before = at.checked_sub(1).and_then(|b| book.pieces.get(b)).filter(|p| !super::common::is_page(p)).map_or("", |_| "<hr class=\"separator\" />\n");
        let body = format!("{before}{}", piece(&book.pieces[*at], *at, style, &media));
        files.push((format!("text/{stem}.xhtml"), xhtml(book, &book.pieces[*at].title, "../style.css", &body).into_bytes()));
        items.push(item(format!("p{:03}", n + 1), format!("text/{stem}.xhtml"), "application/xhtml+xml", ""));
        spine.push(format!("p{:03}", n + 1));
    }
    for (n, (_, name, kind, bytes)) in pictures.into_iter().enumerate() {
        items.push(item(format!("m{:03}", n + 1), format!("media/{name}"), kind, ""));
        files.push((format!("media/{name}"), bytes));
    }
    (files, items, spine)
}

fn zipped(book: &Book) -> zip::result::ZipResult<Vec<u8>> {
    let (files, items, spine) = contents(book);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("mimetype", SimpleFileOptions::default().compression_method(CompressionMethod::Stored))?;
    zip.write_all(b"application/epub+zip")?;
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("META-INF/container.xml", deflated)?;
    zip.write_all(CONTAINER.as_bytes())?;
    zip.start_file("OEBPS/content.opf", deflated)?;
    zip.write_all(opf(book, &items, &spine).as_bytes())?;
    for (path, bytes) in files {
        zip.start_file(format!("OEBPS/{path}"), deflated)?;
        zip.write_all(&bytes)?;
    }
    Ok(zip.finish()?.into_inner())
}

/// The book as one EPUB file.
pub(super) fn epub(book: &Book) -> PubFile {
    PubFile { path: format!("{}.epub", base_name(book)), body: PubBody::Bytes(zipped(book).unwrap_or_default()) }
}
