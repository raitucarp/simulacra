//! The chain read into a book: each entry a piece with its title, byline and blocks, the
//! margin replies to its post as footnotes. The store supplies the posts through
//! [`BookSource`]; a post that is gone (or a version no longer kept) is left out.

use super::blocks::{blocks_of, Block};
use super::spec::{EntryItem, EntryRole, PubMeta, PublicationSpec};
use super::template::TemplateKey;
use crate::domain::data::history::SemVer;
use crate::domain::PostId;
use jiff::Timestamp;

/// A post as the book reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourcePost {
    pub text: String,
    pub author: String,
    pub at: Option<Timestamp>,
    /// The version read.
    pub version: SemVer,
    /// Attached pictures: path and alt text.
    pub images: Vec<(String, String)>,
    /// A link it embeds.
    pub link: Option<String>,
    /// The post it quotes: its text and author.
    pub quoted: Option<(String, String)>,
    /// Margin replies: the words answered, the reply and its author.
    pub margin: Vec<(String, String, String)>,
}

/// Where a book reads its posts from.
pub trait BookSource {
    /// Post `id` at `version` (`None`: the version it shows now).
    fn post(&self, id: &PostId, version: Option<SemVer>) -> Option<SourcePost>;
}

/// A footnote: the words of the post it answers, its text and author.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Footnote {
    pub number: usize,
    pub quote: String,
    pub text: String,
    pub author: String,
}

/// What a piece is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceKind {
    Post,
    Separator,
    Note,
}

/// One entry of the book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    pub kind: PieceKind,
    pub role: EntryRole,
    pub depth: u8,
    /// The outline number (headings of numbered templates).
    pub number: Option<String>,
    pub title: String,
    pub author: String,
    pub at: Option<Timestamp>,
    pub post: Option<(PostId, SemVer)>,
    pub blocks: Vec<Block>,
    pub notes: Vec<Footnote>,
}

/// A cover picture: its file name inside the output, media type and bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cover {
    pub name: String,
    pub media_type: String,
    pub bytes: Vec<u8>,
}

/// A publication ready to be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    /// The publication's post id (the EPUB identifier, the feed id).
    pub id: String,
    pub meta: PubMeta,
    pub template: TemplateKey,
    pub version: SemVer,
    pub at: Timestamp,
    pub pieces: Vec<Piece>,
    pub cover: Option<Cover>,
}

/// The title of a piece: the first line of its text, cut short, without heading marks.
pub fn title_of(text: &str) -> String {
    let line = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or_default();
    let line = line.trim_start_matches('#').trim();
    let cut: String = line.chars().take(80).collect();
    if cut.len() < line.len() { format!("{}…", cut.trim_end()) } else { cut }
}

impl Book {
    /// Reads `spec` through `source`; `id` names the publication, `version` the release.
    pub fn read(id: &str, spec: &PublicationSpec, source: &dyn BookSource, version: SemVer, at: Timestamp) -> Self {
        let numbers = spec.numbers();
        let numbered = spec.template.style().numbered;
        let mut footnote = 0;
        let pieces = spec.entries.iter().zip(numbers).filter_map(|(entry, number)| {
            let number = number.filter(|_| numbered);
            let blank = |kind, title: String| Piece { kind, role: entry.role, depth: entry.depth, number: number.clone(), title, author: String::new(), at: None, post: None, blocks: Vec::new(), notes: Vec::new() };
            Some(match &entry.item {
                EntryItem::Separator => blank(PieceKind::Separator, String::new()),
                EntryItem::Note { text } => Piece { blocks: blocks_of(text), ..blank(PieceKind::Note, title_of(text)) },
                EntryItem::Post { id, version } => {
                    let post = source.post(id, *version)?;
                    let notes = post.margin.iter().map(|(quote, text, author)| {
                        footnote += 1;
                        Footnote { number: footnote, quote: quote.clone(), text: text.clone(), author: author.clone() }
                    }).collect();
                    Piece { author: post.author.clone(), at: post.at, post: Some((id.clone(), post.version)), blocks: post_blocks(&post), notes, ..blank(PieceKind::Post, title_of(&post.text)) }
                }
            })
        }).collect();
        Self { id: id.to_string(), meta: spec.meta.clone(), template: spec.template, version, at, pieces, cover: None }
    }

    /// The pieces that are headings of the contents, with their place in the list.
    pub fn contents(&self) -> impl Iterator<Item = (usize, &Piece)> {
        self.pieces.iter().enumerate().filter(|(_, piece)| piece.kind != PieceKind::Separator && piece.role.is_heading())
    }

    /// Every footnote of the book, in order.
    pub fn footnotes(&self) -> impl Iterator<Item = &Footnote> {
        self.pieces.iter().flat_map(|piece| piece.notes.iter())
    }
}

/// A post's text as blocks, then its quoted post, pictures and embedded link.
fn post_blocks(post: &SourcePost) -> Vec<Block> {
    let mut blocks = blocks_of(&post.text);
    if let Some((text, author)) = &post.quoted {
        blocks.push(Block::Quote { text: text.clone(), by: Some(author.clone()).filter(|a| !a.is_empty()) });
    }
    blocks.extend(post.images.iter().map(|(src, alt)| Block::Image { src: src.clone(), alt: alt.clone() }));
    blocks.extend(post.link.iter().map(|url| Block::Embed { url: url.clone() }));
    blocks
}
