//! Block components: what each tag of the docs becomes.

use super::jsx::{find_close, tag_at, Tag};
use super::lines::dedent;
use super::parts::{Node, PartKind};
use super::Parser;
use crate::docs::level::Level;
use crate::docs::card::Card;
use crate::docs::model::{Block, CalloutKind, FileNode, Shot, ShotSize};
use crate::docs::rich::{Rich, RichLink};

/// Columns of a grid of captures that names none.
const DEFAULT_COLS: usize = 2;
/// The title the site gives the cards at the end of a page.
const NEXT_STEPS: &str = "Next steps";

impl Parser {
    /// Reads the component whose `<` is at `at`; returns where it ends. A tag that cannot be
    /// read gives up its line as text.
    pub(super) fn component(&mut self, src: &str, at: usize, out: &mut Vec<Node>) -> usize {
        let Some(tag) = tag_at(src, at) else { return self.broken_tag(src, at, out) };
        if tag.closing {
            return tag.end;
        }
        if tag.self_closing {
            self.element_of(&tag, "", out);
            return tag.end;
        }
        let (content, end) = find_close(src, tag.end, tag.name).unwrap_or((src.len(), src.len()));
        let inner = dedent(&src[tag.end..content]);
        self.element_of(&tag, &inner, out);
        end
    }

    fn broken_tag(&mut self, src: &str, at: usize, out: &mut Vec<Node>) -> usize {
        let (line, next) = super::lines::line_at(src, at);
        out.push(Block::Paragraph(Rich::unstyled(line)).into());
        next
    }

    /// The node `tag` becomes; an unknown component gives its children (and is noted).
    fn element_of(&mut self, tag: &Tag<'_>, inner: &str, out: &mut Vec<Node>) {
        let title = || tag.text("title");
        match tag.name {
            "Screenshot" => out.push(Block::Screenshot(shot(tag)).into()),
            "ScreenshotGrid" => out.push(self.grid(tag, inner)),
            "Illustration" => out.push(illustration(tag)),
            "Callout" => {
                let kind = CalloutKind::of(&tag.text("type").unwrap_or_default());
                out.push(Block::Callout { kind, title: title(), blocks: self.blocks(inner) }.into());
            }
            "Steps" => {
                let steps = self.parts(inner, PartKind::Step).into_iter().map(|(_, blocks)| blocks).collect();
                out.push(Block::Steps(steps).into());
            }
            "Step" => out.push(Node::Part { kind: PartKind::Step, label: String::new(), blocks: self.blocks(inner) }),
            "Cards" | "FeatureCards" => out.push(Block::Cards { title: None, cards: self.cards(inner) }.into()),
            "NextSteps" => out.push(Block::Cards { title: Some(title().unwrap_or_else(|| NEXT_STEPS.to_string())), cards: self.cards(inner) }.into()),
            "Download" | "DownloadBand" | "DownloadTable" => out.push(Block::Version.into()),
            "Card" | "FeatureCard" | "NextStep" => out.push(Node::Card(self.card(tag, inner))),
            "Tabs" => out.push(self.tabs(tag, inner)),
            "Tab" => out.push(Node::Part { kind: PartKind::Tab, label: tag.text("value").or_else(title).unwrap_or_default(), blocks: self.blocks(inner) }),
            "Accordions" => out.push(Block::Accordions(self.parts(inner, PartKind::Accordion)).into()),
            "Accordion" => out.push(Node::Part { kind: PartKind::Accordion, label: title().unwrap_or_default(), blocks: self.blocks(inner) }),
            "LevelBadge" => out.push(Block::Paragraph(Rich::of(&[Level::badge(tag.text("level"))])).into()),
            "Files" => out.push(Block::Files(self.files(inner)).into()),
            "File" => out.push(Node::File(FileNode { name: tag.text("name").unwrap_or_default(), children: None })),
            "Folder" => out.push(Node::File(FileNode { name: tag.text("name").unwrap_or_default(), children: Some(self.files(inner)) })),
            name => {
                self.note_unknown(name);
                out.extend(self.nodes(inner));
            }
        }
    }

    fn grid(&mut self, tag: &Tag<'_>, inner: &str) -> Node {
        let shots = self.blocks(inner).into_iter().filter_map(|block| if let Block::Screenshot(shot) = block { Some(shot) } else { None }).collect();
        Block::ScreenshotGrid { cols: tag.number("cols").unwrap_or(DEFAULT_COLS).max(1), shots }.into()
    }

    /// A card: its description is the attribute, or the words inside it.
    fn card(&mut self, tag: &Tag<'_>, inner: &str) -> Card {
        let description = tag.text("description").unwrap_or_else(|| inner.trim().to_string());
        let link = tag.text("href").map(|href| RichLink { range: 0..0, href, number: 0 });
        Card { title: tag.text("title").unwrap_or_default(), description: self.rich(&description), link, art: tag.text("illustration"), level: tag.text("level").and_then(|name| Level::of(&name)) }
    }

    /// Tabs, labelled by `items` where a tab names none.
    fn tabs(&mut self, tag: &Tag<'_>, inner: &str) -> Node {
        let items = tag.list("items");
        let panels = self.parts(inner, PartKind::Tab).into_iter().enumerate();
        let labelled = panels.map(|(index, (label, blocks))| {
            let label = if label.is_empty() { items.get(index).cloned().unwrap_or_default() } else { label };
            (label, blocks)
        });
        Block::Tabs(labelled.collect()).into()
    }
}

/// The capture a `<Screenshot>` shows.
fn shot(tag: &Tag<'_>) -> Shot {
    Shot {
        id: tag.text("id").unwrap_or_default(),
        alt: tag.text("alt").unwrap_or_default(),
        caption: tag.text("caption").filter(|caption| !caption.is_empty()),
        size: tag.text("size").and_then(|size| ShotSize::of(&size)),
    }
}

/// `<Illustration id="spot/reading" alt="…" />`.
fn illustration(tag: &Tag<'_>) -> Node {
    let key = tag.text("id").or_else(|| tag.text("name")).unwrap_or_default();
    Block::Illustration { key, alt: tag.text("alt").unwrap_or_default(), caption: tag.text("caption") }.into()
}
