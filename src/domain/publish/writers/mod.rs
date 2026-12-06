//! Writers: a [`Book`] as files of each [`FormatKey`]. Pure: they return the files with paths
//! relative to where they go; the edge writes them (and copies the pictures).

mod common;
mod css;
mod csv;
mod epub;
mod epub_parts;
mod feed;
mod html;
mod html_parts;
mod json;
mod markdown;
mod pdf;
mod pdf_layout;
mod pdf_text;
mod site;
mod text;

pub use csv::CSV_HEADER;
pub use json::JSON_FORMAT;
pub use common::body; // the blocks under a piece's heading, for the preview

use super::book::Book;
use super::format::FormatKey;
use std::path::PathBuf;

/// What a file holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PubBody {
    Bytes(Vec<u8>),
    /// Copied from this file (skipped when it is gone).
    Copy(PathBuf),
}

/// One file written, at a `/`-separated relative path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PubFile {
    pub path: String,
    pub body: PubBody,
}

impl PubFile {
    pub fn text(path: impl Into<String>, text: String) -> Self {
        Self { path: path.into(), body: PubBody::Bytes(text.into_bytes()) }
    }

    /// The file's text, when it was written here as UTF-8.
    pub fn as_text(&self) -> Option<&str> {
        match &self.body {
            PubBody::Bytes(bytes) => std::str::from_utf8(bytes).ok(),
            PubBody::Copy(_) => None,
        }
    }
}

/// `book` as `format`: one file named after its title, or a folder's files.
pub fn write(book: &Book, format: FormatKey) -> Vec<PubFile> {
    match format {
        FormatKey::Print | FormatKey::Pdf => vec![pdf::pdf(book)],
        FormatKey::Epub => vec![epub::epub(book)],
        FormatKey::Html => vec![html::html(book)],
        FormatKey::Site => site::site(book),
        FormatKey::Markdown => vec![markdown::markdown(book)],
        FormatKey::MarkdownFolder => markdown::folder(book),
        FormatKey::Json => vec![json::json(book)],
        FormatKey::Csv => vec![csv::csv(book)],
        FormatKey::Text => vec![text::text(book)],
    }
}
