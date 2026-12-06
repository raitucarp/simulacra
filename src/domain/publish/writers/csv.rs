//! CSV: one row per piece, its text plain.

use super::super::book::{Book, Piece};
use super::common::{base_name, block_plain};
use super::json::kind_key;
use super::PubFile;
use crate::domain::data::export::csv_field;

/// The header row.
pub const CSV_HEADER: &str = "position,kind,role,depth,number,title,author,at,post,version,text";

fn row(position: usize, piece: &Piece) -> String {
    let text = piece.blocks.iter().map(block_plain).collect::<Vec<_>>().join("\n\n");
    let (post, version) = piece.post.as_ref().map(|(id, v)| (id.to_string(), v.to_string())).unwrap_or_default();
    let fields = [
        (position + 1).to_string(),
        kind_key(piece.kind).to_string(),
        piece.role.key().to_string(),
        piece.depth.to_string(),
        piece.number.clone().unwrap_or_default(),
        piece.title.clone(),
        piece.author.clone(),
        piece.at.map(|at| at.to_string()).unwrap_or_default(),
        post,
        version,
        text,
    ];
    fields.iter().map(|field| csv_field(field)).collect::<Vec<_>>().join(",")
}

/// The book as one CSV file.
pub(super) fn csv(book: &Book) -> PubFile {
    let rows: String = book.pieces.iter().enumerate().map(|(n, piece)| row(n, piece) + "\n").collect();
    PubFile::text(format!("{}.csv", base_name(book)), format!("{CSV_HEADER}\n{rows}"))
}
