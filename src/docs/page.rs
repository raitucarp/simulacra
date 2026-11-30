//! One parsed page.

use super::frontmatter;
use super::level::Level;
use super::meta::PageMeta;
use super::model::Block;
use super::parse::parse;
use super::rich::{Rich, RichLink};
use std::collections::BTreeSet;

/// Heading levels listed in the table of contents.
const TOC_LEVELS: std::ops::RangeInclusive<u8> = 2..=4;

/// A page as it is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub icon: Option<String>,
    pub level: Option<Level>,
    pub illustration: Option<String>,
    pub blocks: Vec<Block>,
    pub toc: Vec<TocEntry>,
    /// Where each link leads, as written, in reading order (a link's number is its place here).
    pub links: Vec<String>,
    /// Components the parser does not know (drawn as their children).
    pub unknown: BTreeSet<String>,
}

/// A heading of the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TocEntry {
    pub level: u8,
    pub anchor: String,
    pub text: String,
}

impl Page {
    /// Parses the source of page `slug`.
    pub fn parse(slug: &str, source: &str, mac: bool) -> Self {
        let (matter, body) = frontmatter::split(source);
        let mut parsed = parse(body, mac);
        let mut links = Vec::new();
        number_links(&mut parsed.blocks, &mut links);
        let mut toc = Vec::new();
        collect_headings(&parsed.blocks, &mut toc);
        Self {
            slug: slug.to_string(),
            title: matter.title,
            description: matter.description,
            icon: matter.icon,
            level: matter.level,
            illustration: matter.illustration,
            blocks: parsed.blocks,
            toc,
            links,
            unknown: parsed.unknown,
        }
    }

    /// Gives the cards that only name a page (`<NextStep href>`) that page's words and picture.
    pub fn fill_cards<'a>(&mut self, meta: impl Fn(&str) -> Option<&'a PageMeta>) {
        for block in &mut self.blocks {
            let Block::Cards { cards, .. } = block else { continue };
            for card in cards.iter_mut() {
                if let Some(meta) = card.link.as_ref().and_then(|link| meta(&link.href)) {
                    card.take_from(meta);
                }
            }
        }
    }

    /// Whether the page has `anchor` (the page itself is the empty one).
    pub fn has_anchor(&self, anchor: &str) -> bool {
        anchor.is_empty() || all_headings(&self.blocks).any(|found| found == anchor)
    }
}

fn number(link: &mut RichLink, links: &mut Vec<String>) {
    link.number = links.len();
    links.push(link.href.clone());
}

fn number_rich(rich: &mut Rich, links: &mut Vec<String>) {
    rich.links.iter_mut().for_each(|link| number(link, links));
}

/// Numbers every link in reading order.
fn number_links(blocks: &mut [Block], links: &mut Vec<String>) {
    for block in blocks {
        match block {
            Block::Heading { text, .. } | Block::Paragraph(text) => number_rich(text, links),
            Block::Table(table) => table.header.iter_mut().chain(table.rows.iter_mut().flatten()).for_each(|cell| number_rich(cell, links)),
            Block::Cards { cards, .. } => {
                for card in cards {
                    card.link.iter_mut().for_each(|link| number(link, links));
                    number_rich(&mut card.description, links);
                }
            }
            other => other.children_mut().into_iter().for_each(|children| number_links(children, links)),
        }
    }
}

fn collect_headings(blocks: &[Block], toc: &mut Vec<TocEntry>) {
    for block in blocks {
        if let Block::Heading { level, anchor, text } = block {
            if TOC_LEVELS.contains(level) {
                toc.push(TocEntry { level: *level, anchor: anchor.clone(), text: text.plain() });
            }
        }
        block.children().into_iter().for_each(|children| collect_headings(children, toc));
    }
}

/// The anchors of every heading, nested ones included.
fn all_headings(blocks: &[Block]) -> Box<dyn Iterator<Item = &str> + '_> {
    Box::new(blocks.iter().flat_map(|block| {
        let own = if let Block::Heading { anchor, .. } = block { Some(anchor.as_str()) } else { None };
        own.into_iter().chain(block.children().into_iter().flat_map(|children| all_headings(children)))
    }))
}
