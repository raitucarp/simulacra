//! The links a row holds, for moving through them with the keyboard.

use super::rows::RowKind;
use crate::docs::{Block, Rich};

fn numbers(rich: &Rich) -> impl Iterator<Item = usize> + '_ {
    rich.links.iter().map(|link| link.number)
}

fn block_links(block: &Block, out: &mut Vec<usize>) {
    match block {
        Block::Heading { text, .. } | Block::Paragraph(text) => out.extend(numbers(text)),
        Block::Table(table) => table.header.iter().chain(table.rows.iter().flatten()).for_each(|cell| out.extend(numbers(cell))),
        Block::Cards { cards, .. } => cards.iter().for_each(|card| {
            out.extend(card.link.iter().map(|link| link.number));
            out.extend(numbers(&card.description));
        }),
        other => other.children().into_iter().flatten().for_each(|child| block_links(child, out)),
    }
}

/// The numbers of the links `kind` shows, in reading order.
pub fn links_of(kind: &RowKind) -> Vec<usize> {
    let mut out = Vec::new();
    match kind {
        RowKind::Block(block) => block_links(block, &mut out),
        RowKind::Heading { text, .. } => out.extend(numbers(text)),
        RowKind::TableRow(row) => row.cells.iter().for_each(|cell| out.extend(numbers(cell))),
        RowKind::Header | RowKind::Contents | RowKind::Tabs { .. } | RowKind::Accordion { .. } | RowKind::Footer => {}
    }
    out
}

/// The link after (or before) `cursor` among `links`; `None` past either end.
pub fn step_link(links: &[usize], cursor: Option<usize>, forward: bool) -> Option<usize> {
    let at = cursor.and_then(|cursor| links.iter().position(|number| *number == cursor));
    let next = match (at, forward) {
        (None, true) => 0,
        (None, false) => links.len().checked_sub(1)?,
        (Some(at), true) => at + 1,
        (Some(at), false) => at.checked_sub(1)?,
    };
    links.get(next).copied()
}
