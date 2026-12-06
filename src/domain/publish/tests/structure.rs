//! Structural checks of the formats whose bytes are not compared: EPUB, PDF, the site, the
//! folders and plain text.

use super::{book, book_unpinned};
use crate::domain::publish::format::FormatKey;
use crate::domain::publish::writers::{write, PubBody, PubFile};
use std::io::{Cursor, Read};

fn one(format: FormatKey) -> PubFile {
    let mut files = write(&book(), format);
    assert_eq!(files.len(), 1, "{format:?} is one file");
    files.remove(0)
}

fn bytes(file: &PubFile) -> &[u8] {
    match &file.body {
        PubBody::Bytes(bytes) => bytes,
        PubBody::Copy(_) => panic!("written, not copied"),
    }
}

fn entry(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str) -> String {
    let mut text = String::new();
    zip.by_name(name).unwrap_or_else(|_| panic!("{name}")).read_to_string(&mut text).expect("utf-8");
    text
}

#[test]
fn the_epub_is_a_valid_package() {
    let file = one(FormatKey::Epub);
    assert_eq!(file.path, "small-rooms.epub");
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes(&file))).expect("a zip");
    {
        let first = zip.by_index(0).expect("first entry");
        assert_eq!(first.name().expect("a name"), "mimetype");
        assert_eq!(first.compression(), zip::CompressionMethod::Stored);
    }
    assert_eq!(entry(&mut zip, "mimetype"), "application/epub+zip");
    assert!(entry(&mut zip, "META-INF/container.xml").contains("full-path=\"OEBPS/content.opf\""));
    let opf = entry(&mut zip, "OEBPS/content.opf");
    for needle in ["properties=\"nav\"", "properties=\"cover-image\"", "<spine>", "<itemref idref=\"p001\" />", "urn:simulacra:pub_1", "<dc:language>en</dc:language>", "dcterms:modified\">2026-12-01T09:00:00Z<"] {
        assert!(opf.contains(needle), "the package has {needle}");
    }
    assert!(entry(&mut zip, "OEBPS/nav.xhtml").contains("epub:type=\"toc\""));
    assert!(entry(&mut zip, "OEBPS/cover.svg").contains("Small Rooms"));
    let pages: Vec<String> = zip.file_names().filter_map(Result::ok).filter(|n| n.starts_with("OEBPS/text/")).map(|n| n.to_string()).collect();
    assert_eq!(pages.len(), 5, "every entry but the separator: {pages:?}");
    let interlude = pages.iter().find(|n| n.contains("05-")).expect("the interlude").clone();
    assert!(entry(&mut zip, &interlude).contains("<hr class=\"separator\" />"), "the separator opens the page after it");
}

#[test]
fn the_pdf_parses_with_its_pages() {
    for format in [FormatKey::Pdf, FormatKey::Print] {
        let file = one(format);
        assert_eq!(file.path, "small-rooms.pdf");
        let doc = lopdf::Document::load_mem(bytes(&file)).expect("a PDF");
        assert!(doc.get_pages().len() >= 2, "a title page and more");
        let catalog = doc.catalog().expect("a catalog");
        assert!(catalog.get(b"Pages").is_ok());
        assert!(bytes(&file).starts_with(b"%PDF-1.7"));
    }
}

#[test]
fn the_site_has_an_index_pages_a_feed_and_its_pictures() {
    let files = write(&book_unpinned(), FormatKey::Site);
    let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
    for path in ["index.html", "style.css", "feed.xml", "entries/01-what-is-kept-is-loved.html", "entries/03-beginnings.html", "media/01-path.png"] {
        assert!(paths.contains(&path), "the site has {path}: {paths:?}");
    }
    let page = files.iter().find(|f| f.path == "entries/04-walks.html").and_then(PubFile::as_text).expect("walks");
    assert!(page.contains("src=\"../media/01-path.png\"") && page.contains("rel=\"prev\"") && page.contains("rel=\"next\""));
    assert!(page.contains("<a class=\"embed\" href=\"https://example.com/walks\">"));
    let feed = files.iter().find(|f| f.path == "feed.xml").and_then(PubFile::as_text).expect("feed");
    assert!(feed.contains("<id>urn:simulacra:pub_1</id>") && feed.matches("<entry>").count() == 3);
    assert!(matches!(&files.iter().find(|f| f.path == "media/01-path.png").expect("picture").body, PubBody::Copy(path) if path.ends_with("path.png")));
}

#[test]
fn the_markdown_folder_has_an_index_and_a_file_per_entry() {
    let files = write(&book(), FormatKey::MarkdownFolder);
    let index = files[0].as_text().expect("index");
    assert_eq!(files[0].path, "index.md");
    assert!(index.contains("1. [What is kept is ||loved||.](01-what-is-kept-is-loved.md)"));
    assert_eq!(files.len(), 6);
    assert!(files.iter().any(|f| f.path == "03-beginnings.md" && f.as_text().is_some_and(|t| t.contains("[^1]:"))));
}

#[test]
fn plain_text_takes_the_marks_off() {
    let file = one(FormatKey::Text);
    let text = file.as_text().expect("text");
    assert_eq!(file.path, "small-rooms.txt");
    assert!(text.starts_with("Small Rooms\n###########\nNotes on writing\nAda"));
    assert!(text.contains("What is kept is loved.") && !text.contains("||"));
    assert!(text.contains("[1] “small rooms” — Like the attic. (Jun)"));
    assert!(text.contains("* * *") && text.ends_with("CC BY 4.0 · v1.2.0\n"));
}

#[test]
fn every_format_writes_something() {
    for format in FormatKey::ALL {
        let files = write(&book(), *format);
        assert!(!files.is_empty(), "{format:?}");
        assert!(files.iter().all(|f| !matches!(&f.body, PubBody::Bytes(b) if b.is_empty())), "{format:?} wrote an empty file");
        assert_eq!(format.is_folder(), files.len() > 1, "{format:?}");
    }
}
