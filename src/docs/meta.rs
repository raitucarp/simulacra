//! [`PageMeta`]: what a page says about itself.

use super::level::Level;

/// What a page is called, without its body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageMeta {
    /// Its path without `index` or the extension (the home page is the empty one).
    pub slug: String,
    pub file: String,
    pub title: String,
    pub description: String,
    pub icon: Option<String>,
    pub level: Option<Level>,
    pub illustration: Option<String>,
    /// The page is a folder's `index.mdx`.
    pub is_folder: bool,
}
