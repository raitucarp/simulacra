mod blocks;
mod bundle;
mod components;
mod inline;
mod library;
mod parity;
mod search;
mod text;

use super::model::Block;
use super::parse::parse;

/// The blocks of `source`.
fn blocks(source: &str) -> Vec<Block> {
    parse(source, false).blocks
}

/// The words of each paragraph of `blocks`.
fn paragraphs(blocks: &[Block]) -> Vec<String> {
    blocks.iter().filter_map(|block| if let Block::Paragraph(text) = block { Some(text.plain()) } else { None }).collect()
}
