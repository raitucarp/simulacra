//! Finding a heading inside a tab or an accordion that does not show, and what to open so it
//! does (the ids are those of [`super::rows`]).

use super::rows::Choices;
use crate::docs::Block;

/// Opens what hides heading `anchor` of `blocks`; `false` when they do not have it.
pub fn reveal(blocks: &[Block], anchor: &str, choices: &mut Choices) -> bool {
    inside(blocks, "", anchor, choices)
}

fn inside(blocks: &[Block], path: &str, anchor: &str, choices: &mut Choices) -> bool {
    blocks.iter().enumerate().any(|(index, block)| in_block(block, format!("{path}/{index}"), anchor, choices))
}

fn in_block(block: &Block, id: String, anchor: &str, choices: &mut Choices) -> bool {
    let part = |at: usize| format!("{id}/{at}");
    match block {
        Block::Heading { anchor: found, .. } => found == anchor,
        Block::Steps(steps) => steps.iter().enumerate().any(|(at, blocks)| inside(blocks, &part(at), anchor, choices)),
        Block::Tabs(panels) => {
            let found = panels.iter().enumerate().position(|(at, (_, blocks))| inside(blocks, &part(at), anchor, choices));
            found.map(|at| choices.tabs.insert(id, at)).is_some()
        }
        Block::Accordions(sections) => {
            let found = sections.iter().enumerate().position(|(at, (_, blocks))| inside(blocks, &part(at), anchor, choices));
            found.map(|at| choices.open.insert(part(at))).is_some()
        }
        _ => false,
    }
}
