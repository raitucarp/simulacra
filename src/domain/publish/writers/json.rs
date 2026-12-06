//! JSON: the book with its metadata, each piece with its blocks and footnotes.

use super::super::blocks::Block;
use super::super::book::{Book, Piece, PieceKind};
use super::common::base_name;
use super::PubFile;
use serde_json::{json, Value};

/// The `format` field.
pub const JSON_FORMAT: &str = "simulacra-publication";

fn block(block: &Block) -> Value {
    match block {
        Block::Paragraph(text) => json!({ "type": "paragraph", "text": text }),
        Block::Heading(text) => json!({ "type": "heading", "text": text }),
        Block::Quote { text, by } => json!({ "type": "quote", "text": text, "by": by }),
        Block::List { ordered, items } => json!({ "type": "list", "ordered": ordered, "items": items }),
        Block::Code { lang, text } => json!({ "type": "code", "lang": lang, "text": text }),
        Block::Image { src, alt } => json!({ "type": "image", "src": src, "alt": alt }),
        Block::Embed { url } => json!({ "type": "embed", "url": url }),
    }
}

pub(super) fn kind_key(kind: PieceKind) -> &'static str {
    match kind {
        PieceKind::Post => "post",
        PieceKind::Separator => "separator",
        PieceKind::Note => "note",
    }
}

fn piece(piece: &Piece) -> Value {
    let notes: Vec<Value> = piece.notes.iter().map(|n| json!({ "number": n.number, "quote": n.quote, "text": n.text, "author": n.author })).collect();
    json!({
        "kind": kind_key(piece.kind),
        "role": piece.role.key(),
        "depth": piece.depth,
        "number": piece.number,
        "title": piece.title,
        "author": piece.author,
        "at": piece.at.map(|at| at.to_string()),
        "post": piece.post.as_ref().map(|(id, _)| id.to_string()),
        "version": piece.post.as_ref().map(|(_, version)| version.to_string()),
        "blocks": piece.blocks.iter().map(block).collect::<Vec<_>>(),
        "notes": notes,
    })
}

/// The book as one JSON file.
pub(super) fn json(book: &Book) -> PubFile {
    let value = json!({
        "format": JSON_FORMAT,
        "version": book.version.to_string(),
        "id": book.id,
        "meta": book.meta,
        "template": book.template.key(),
        "at": book.at.to_string(),
        "pieces": book.pieces.iter().map(piece).collect::<Vec<_>>(),
    });
    PubFile::text(format!("{}.json", base_name(book)), serde_json::to_string_pretty(&value).unwrap_or_default() + "\n")
}
