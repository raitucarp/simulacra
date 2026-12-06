//! A print-ready PDF (A5) with the base-14 fonts, so it needs no font files: the lines of
//! [`super::pdf_layout`] set on pages, each numbered at its foot.

use super::super::book::Book;
use super::common::base_name;
use super::pdf_layout::{lines, Line};
use super::pdf_text::{base_font, literal, width, Face};
use super::{PubBody, PubFile};
use lopdf::{dictionary, Document, Object, Stream, StringFormat};

const PAGE: (f32, f32) = (420.0, 595.0);
const LEFT: f32 = 50.0;
const TOP: f32 = 545.0;
const BOTTOM: f32 = 60.0;
const LEADING: f32 = 1.35;

/// The lines placed on pages: each with its height from the page's foot.
fn paginate(lines: Vec<Line>) -> Vec<Vec<(Line, f32)>> {
    let mut pages: Vec<Vec<(Line, f32)>> = vec![Vec::new()];
    let mut y = TOP;
    for line in lines {
        let Line::Text { size, gap, .. } = &line else {
            if pages.last().is_some_and(|page| !page.is_empty()) {
                pages.push(Vec::new());
            }
            y = TOP;
            continue;
        };
        let fresh = pages.last().is_some_and(Vec::is_empty);
        let step = size * LEADING + if fresh { 0.0 } else { *gap };
        if y - step < BOTTOM && !fresh {
            pages.push(Vec::new());
            y = TOP - size * LEADING;
        } else {
            y -= step;
        }
        if let Some(page) = pages.last_mut() {
            page.push((line, y));
        }
    }
    pages.retain(|page| !page.is_empty());
    pages
}

fn show(out: &mut Vec<u8>, face: Face, size: f32, x: f32, y: f32, text: &str) {
    out.extend_from_slice(format!("/{} {size:.1} Tf 1 0 0 1 {x:.1} {y:.1} Tm ", face.resource()).as_bytes());
    out.extend_from_slice(&literal(text));
    out.extend_from_slice(b" Tj\n");
}

/// The content stream of page `number`.
fn content(page: &[(Line, f32)], number: usize) -> Vec<u8> {
    let mut out = b"BT\n".to_vec();
    for (line, y) in page {
        if let Line::Text { face, size, indent, text, .. } = line {
            show(&mut out, *face, *size, LEFT + indent, *y, text);
        }
    }
    let folio = number.to_string();
    show(&mut out, Face::Regular, 9.0, (PAGE.0 - width(&folio, Face::Regular, 9.0)) / 2.0, 30.0, &folio);
    out.extend_from_slice(b"ET\n");
    out
}

/// `text` as a PDF text string (UTF-16 with its byte-order mark), for the document's info.
fn info_text(text: &str) -> Object {
    let bytes = [0xFE, 0xFF].into_iter().chain(text.encode_utf16().flat_map(u16::to_be_bytes)).collect();
    Object::String(bytes, StringFormat::Hexadecimal)
}

fn document(book: &Book) -> Document {
    let mut doc = Document::with_version("1.7");
    let pages_id = doc.new_object_id();
    let serif = book.template.style().serif;
    let mut fonts = lopdf::Dictionary::new();
    for face in [Face::Regular, Face::Bold, Face::Italic, Face::Mono] {
        let font = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => base_font(face, serif), "Encoding" => "WinAnsiEncoding" });
        fonts.set(face.resource(), font);
    }
    let resources = doc.add_object(dictionary! { "Font" => fonts });
    let pages = paginate(lines(book));
    let kids: Vec<Object> = pages.iter().enumerate().map(|(n, page)| {
        let stream = doc.add_object(Stream::new(dictionary! {}, content(page, n + 1)));
        doc.add_object(dictionary! { "Type" => "Page", "Parent" => pages_id, "Contents" => stream }).into()
    }).collect();
    let count = kids.len() as i64;
    let media_box: Vec<Object> = vec![0.into(), 0.into(), PAGE.0.into(), PAGE.1.into()];
    doc.objects.insert(pages_id, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count, "Resources" => resources, "MediaBox" => media_box }));
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    let info = doc.add_object(dictionary! { "Title" => info_text(&book.meta.title), "Author" => info_text(&book.meta.author), "Producer" => info_text("Simulacra") });
    doc.trailer.set("Root", catalog);
    doc.trailer.set("Info", info);
    doc
}

/// The book as one PDF file.
pub(super) fn pdf(book: &Book) -> PubFile {
    let mut bytes = Vec::new();
    let saved = document(book).save_to(&mut bytes);
    PubFile { path: format!("{}.pdf", base_name(book)), body: PubBody::Bytes(if saved.is_ok() { bytes } else { Vec::new() }) }
}
