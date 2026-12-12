//! Publications: a chain of posts published as one text, offline or online. A publication is
//! itself a post (of the publication kind), kept off the timeline like rules; everything here is
//! pure:
//!
//! - [`spec`]: what a publication says (stored as its post's `kind_json`): the chain, the
//!   metadata, the template and the releases;
//! - [`chain`]: arranging the chain (order, nesting, roles, pins, separators, interludes);
//! - [`template`], [`format`], [`target`]: how it looks, what it is written as, where it goes;
//! - [`release`]: what each publish recorded, the next version number and the difference;
//! - [`book`]: the chain read into pieces and blocks ([`blocks`]), which every writer in
//!   [`writers`] turns into files.

pub mod blocks;
pub mod book;
pub mod chain;
pub mod chain_steps; // P15: Move up / Move down
pub mod format;
pub mod inline;
pub mod release;
pub mod spec;
pub mod target;
pub mod template;
pub mod writers;

#[cfg(test)]
mod tests;

pub use book::{Book, BookSource, Footnote, Piece, PieceKind, SourcePost};
pub use blocks::Block;
pub use format::FormatKey;
pub use release::{Release, ReleaseDiff};
pub use spec::{ChainEntry, EntryItem, EntryRole, PubMeta, PublicationSpec};
pub use target::{TargetKind, PublishTarget};
pub use template::TemplateKey;
pub use writers::{write, PubBody, PubFile};
