//! MDX source to [`Block`]s: the subset the docs are written in (headings, paragraphs, lists,
//! tables, quotes, fenced code and the components of [`super::components`]).
//!
//! The parser never fails: an unknown component gives its children (and is named in
//! [`Parsed::unknown`], which a test keeps empty), and malformed markup stays text.

mod blocks;
mod delims;
mod entities;
mod flow;
mod inline;
mod jsx;
mod lines;
mod list;
mod parts;
mod run;
mod table;

use super::model::Block;
use super::rich::{Inline, Rich};
use super::slug::Slugger;
use std::collections::BTreeSet;

pub use jsx::{tag_at, Tag};

/// A parsed body.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Parsed {
    pub blocks: Vec<Block>,
    /// Components the parser does not know.
    pub unknown: BTreeSet<String>,
}

/// The state shared by the parts of one page.
#[derive(Debug, Default)]
pub struct Parser {
    slugger: Slugger,
    unknown: BTreeSet<String>,
    /// Write chords the macOS way.
    mac: bool,
}

/// Parses `body` (LF line ends, no frontmatter); `mac` writes chords the macOS way.
pub fn parse(body: &str, mac: bool) -> Parsed {
    let mut parser = Parser { mac, ..Parser::default() };
    let blocks = parser.blocks(body);
    Parsed { blocks, unknown: parser.unknown }
}

/// The styled text of one line of inline content.
pub fn parse_inline(text: &str, mac: bool) -> Rich {
    Parser { mac, ..Parser::default() }.rich(text)
}

impl Parser {
    /// The inline content of `text` as styled text.
    fn rich(&mut self, text: &str) -> Rich {
        Rich::of(&self.inline(text.trim()))
    }

    fn note_unknown(&mut self, name: &str) {
        self.unknown.insert(name.to_string());
    }

    /// The anchor of the next heading of the page.
    fn anchor(&mut self, text: &str) -> String {
        self.slugger.next(text)
    }
}

/// The words of `inlines`.
fn plain(inlines: &[Inline]) -> String {
    Rich::of(inlines).plain()
}
