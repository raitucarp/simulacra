//! The in-app documentation (WS6): the website's pages (`docs/content/docs/**/*.mdx`), read
//! from the same files the site is built from, parsed from the MDX subset they use.
//!
//! - [`bundle`]: the embedded pages, `meta.json` files and screenshots.
//! - [`parse`]: MDX source to [`Block`]s of [`Rich`] text.
//! - [`page`] / [`library`]: one parsed page; every page, its tree, order and breadcrumbs.
//! - [`tree`]: the navigation tree of the `meta.json` files.
//! - [`link`]: where a link of a page leads.
//! - [`search`]: the word index over every section of every page.
//! - [`learn`]: the pages "Learn more" links open.
//!
//! Nothing here knows about gpui; `crate::ui::features::docs` draws it.

pub mod bundle;
pub mod card;
pub mod components;
pub mod frontmatter;
pub mod learn;
pub mod level;
pub mod library;
pub mod link;
pub mod meta;
pub mod model;
pub mod page;
pub mod parse;
pub mod rich;
pub mod search;
pub mod slug;
pub mod tree;

#[cfg(test)]
mod tests;

pub use card::Card;
pub use learn::LearnTopic;
pub use level::Level;
pub use library::{library, Library};
pub use link::LinkTarget;
pub use meta::PageMeta;
pub use model::{Block, CalloutKind, FileNode, ListItem, Shot, ShotSize, Table};
pub use page::{Page, TocEntry};
pub use rich::{Rich, RichLink, RichSpan, RichStyle};
pub use tree::{NavFolder, NavNode, NavPage};
