//! The parts components are made of (a step of `<Steps>`, a card of `<Cards>`): kept apart from
//! blocks while a component is read, and turned into blocks where they stand on their own.

use super::Parser;
use crate::docs::card::Card;
use crate::docs::model::{Block, FileNode};

/// What a part belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartKind {
    Step,
    Tab,
    Accordion,
}

/// A block, or a part waiting for its component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Block(Block),
    Part { kind: PartKind, label: String, blocks: Vec<Block> },
    Card(Card),
    File(FileNode),
}

impl From<Block> for Node {
    fn from(block: Block) -> Self {
        Self::Block(block)
    }
}

/// The blocks of `nodes`: a stray step or tab gives its blocks, a stray card a row of one.
pub fn settle(nodes: Vec<Node>) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    for node in nodes {
        match node {
            Node::Block(block) => out.push(block),
            Node::Part { kind: PartKind::Accordion, label, blocks } => match out.last_mut() {
                Some(Block::Accordions(sections)) => sections.push((label, blocks)),
                _ => out.push(Block::Accordions(vec![(label, blocks)])),
            },
            Node::Part { blocks, .. } => out.extend(blocks),
            Node::Card(card) => match out.last_mut() {
                Some(Block::Cards { title: None, cards }) => cards.push(card),
                _ => out.push(Block::Cards { title: None, cards: vec![card] }),
            },
            Node::File(file) => match out.last_mut() {
                Some(Block::Files(files)) => files.push(file),
                _ => out.push(Block::Files(vec![file])),
            },
        }
    }
    out
}

impl Parser {
    /// The `(label, blocks)` of every `kind` part of `content`; blocks between parts join the
    /// part before them (or make one of their own).
    pub(super) fn parts(&mut self, content: &str, kind: PartKind) -> Vec<(String, Vec<Block>)> {
        let mut parts: Vec<(String, Vec<Block>)> = Vec::new();
        for node in self.nodes(content) {
            match node {
                Node::Part { kind: found, label, blocks } if found == kind => parts.push((label, blocks)),
                other => {
                    let blocks = settle(vec![other]);
                    match parts.last_mut() {
                        Some((_, last)) => last.extend(blocks),
                        None => parts.push((String::new(), blocks)),
                    }
                }
            }
        }
        parts
    }

    /// The file tree of `content`.
    pub(super) fn files(&mut self, content: &str) -> Vec<FileNode> {
        self.nodes(content).into_iter().filter_map(|node| if let Node::File(file) = node { Some(file) } else { None }).collect()
    }

    /// The cards of `content`.
    pub(super) fn cards(&mut self, content: &str) -> Vec<Card> {
        self.nodes(content).into_iter().filter_map(|node| if let Node::Card(card) = node { Some(card) } else { None }).collect()
    }
}
