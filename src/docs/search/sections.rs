//! The sections of a page: what stands under each heading, as plain text.

use crate::docs::model::{Block, FileNode};
use crate::docs::page::Page;

/// The text under one heading (or above the first one).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub slug: String,
    pub page_title: String,
    /// `None` for the top of the page.
    pub anchor: Option<String>,
    pub heading: Option<String>,
    pub text: String,
}

impl Section {
    /// The section's titles, each repeated so that a match in one counts more.
    pub(super) fn weighted_title(&self, page: usize, heading: usize) -> String {
        let own = self.heading.as_deref().unwrap_or(&self.page_title);
        format!("{} {}", vec![self.page_title.as_str(); page].join(" "), vec![own; heading].join(" "))
    }
}

/// The sections of `page`, in order.
pub fn sections_of(page: &Page) -> Vec<Section> {
    let top = Section { slug: page.slug.clone(), page_title: page.title.clone(), anchor: None, heading: None, text: page.description.clone() };
    let mut sections = vec![top];
    collect(&page.blocks, &mut sections);
    sections
}

fn collect(blocks: &[Block], sections: &mut Vec<Section>) {
    for block in blocks {
        if let Block::Heading { anchor, text, .. } = block {
            let Some(last) = sections.last() else { return };
            let next = Section { anchor: Some(anchor.clone()), heading: Some(text.plain()), text: String::new(), ..last.clone() };
            sections.push(next);
            continue;
        }
        if let Some(section) = sections.last_mut() {
            own_text(block, &mut section.text);
        }
        block.children().into_iter().for_each(|children| collect(children, sections));
    }
}

fn add(text: &str, out: &mut String) {
    let text = text.trim();
    if !text.is_empty() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(text);
    }
}

/// The words `block` holds itself (not those of the blocks inside it).
fn own_text(block: &Block, out: &mut String) {
    match block {
        Block::Paragraph(text) => add(&text.plain(), out),
        Block::Table(table) => table.header.iter().chain(table.rows.iter().flatten()).for_each(|cell| add(&cell.plain(), out)),
        Block::Code { code, .. } => add(code, out),
        Block::Image { alt, .. } => add(alt, out),
        Block::Callout { title, .. } => add(title.as_deref().unwrap_or_default(), out),
        Block::Cards { cards, .. } => cards.iter().for_each(|card| {
            add(&card.title, out);
            add(&card.description.plain(), out);
        }),
        Block::Tabs(panels) | Block::Accordions(panels) => panels.iter().for_each(|(label, _)| add(label, out)),
        Block::Files(files) => files.iter().for_each(|file| add_file(file, out)),
        Block::Screenshot(shot) => add(shot.caption.as_deref().unwrap_or_default(), out),
        Block::ScreenshotGrid { shots, .. } => shots.iter().for_each(|shot| add(shot.caption.as_deref().unwrap_or_default(), out)),
        Block::Illustration { caption, .. } => add(caption.as_deref().unwrap_or_default(), out),
        Block::Heading { .. } | Block::List { .. } | Block::Quote(_) | Block::Rule | Block::Version | Block::Steps(_) => {}
    }
}

fn add_file(file: &FileNode, out: &mut String) {
    add(&file.name, out);
    file.children.iter().flatten().for_each(|child| add_file(child, out));
}
