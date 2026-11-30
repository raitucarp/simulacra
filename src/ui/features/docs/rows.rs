//! A page as the rows of a virtualized list: each block is a row of its own, and the blocks
//! inside steps, tabs, accordions and tables are rows too, so a long page draws only what
//! shows and any heading can be scrolled to.

use super::table_rows::{table_rows, TableRow};
use crate::docs::{Block, Page, Rich};
use std::collections::{HashMap, HashSet};

/// What the reader picked on a page: the open tab of each group, the open accordions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Choices {
    pub tabs: HashMap<String, usize>,
    pub open: HashSet<String>,
}

/// One row.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub kind: RowKind,
    /// What the row sits in, outermost first.
    pub frames: Vec<Frame>,
}

/// What a row shows.
#[derive(Debug, Clone, PartialEq)]
pub enum RowKind {
    /// Breadcrumbs, title and description.
    Header,
    /// The contents of the page, where there is no rail for them.
    Contents,
    Block(Block),
    Heading { level: u8, anchor: String, text: Rich },
    TableRow(TableRow),
    Tabs { id: String, labels: Vec<String>, active: usize },
    Accordion { id: String, title: String, open: bool },
    /// The pages before and after.
    Footer,
}

/// What a row sits in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frame {
    /// A numbered step; `first` on the row carrying the number, `last` in the last step.
    Step { number: usize, first: bool, last: bool },
    /// The body of a tab or an accordion.
    Panel,
}

/// The rows of `page`.
pub fn rows_of(page: &Page, choices: &Choices) -> Vec<Row> {
    let mut rows = Rows { choices, out: Vec::new(), frames: Vec::new() };
    rows.push(RowKind::Header);
    rows.push(RowKind::Contents);
    rows.blocks(&page.blocks, "");
    rows.push(RowKind::Footer);
    rows.out
}

/// The row of heading `anchor`.
pub fn row_of_anchor(rows: &[Row], anchor: &str) -> Option<usize> {
    rows.iter().position(|row| matches!(&row.kind, RowKind::Heading { anchor: found, .. } if found == anchor))
}

struct Rows<'a> {
    choices: &'a Choices,
    out: Vec<Row>,
    frames: Vec<Frame>,
}

impl Rows<'_> {
    fn push(&mut self, kind: RowKind) {
        self.out.push(Row { kind, frames: self.frames.clone() });
    }

    /// The rows of `blocks`; `path` keeps the ids of tabs and accordions unique and stable.
    fn blocks(&mut self, blocks: &[Block], path: &str) {
        for (index, block) in blocks.iter().enumerate() {
            self.block(block, format!("{path}/{index}"));
        }
    }

    fn block(&mut self, block: &Block, id: String) {
        match block {
            Block::Heading { level, anchor, text } => self.push(RowKind::Heading { level: *level, anchor: anchor.clone(), text: text.clone() }),
            Block::Table(table) => {
                table_rows(table).into_iter().for_each(|row| self.push(RowKind::TableRow(row)));
            }
            Block::Steps(steps) => {
                for (at, blocks) in steps.iter().enumerate() {
                    self.step(blocks, at, at + 1 == steps.len(), format!("{id}/{at}"));
                }
            }
            Block::Tabs(panels) => {
                let active = self.choices.tabs.get(&id).copied().unwrap_or(0).min(panels.len().saturating_sub(1));
                self.push(RowKind::Tabs { id: id.clone(), labels: panels.iter().map(|(label, _)| label.clone()).collect(), active });
                if let Some((_, blocks)) = panels.get(active) {
                    self.panel(blocks, format!("{id}/{active}"));
                }
            }
            Block::Accordions(sections) => {
                for (at, (title, blocks)) in sections.iter().enumerate() {
                    let id = format!("{id}/{at}");
                    let open = self.choices.open.contains(&id);
                    self.push(RowKind::Accordion { id: id.clone(), title: title.clone(), open });
                    if open {
                        self.panel(blocks, id);
                    }
                }
            }
            other => self.push(RowKind::Block(other.clone())),
        }
    }

    fn panel(&mut self, blocks: &[Block], path: String) {
        self.frames.push(Frame::Panel);
        self.blocks(blocks, &path);
        self.frames.pop();
    }

    fn step(&mut self, blocks: &[Block], at: usize, last: bool, path: String) {
        let start = self.out.len();
        let depth = self.frames.len();
        self.frames.push(Frame::Step { number: at + 1, first: false, last });
        self.blocks(blocks, &path);
        self.frames.pop();
        if let Some(Frame::Step { first, .. }) = self.out.get_mut(start).and_then(|row| row.frames.get_mut(depth)) {
            *first = true;
        }
    }
}
