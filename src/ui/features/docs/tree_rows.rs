//! The page tree as the rows that show: folders open on click (and around the open page), and
//! the arrow keys move through the rows as in any tree.

use crate::docs::NavNode;
use std::collections::HashSet;

/// One visible row of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeRow {
    pub depth: usize,
    pub title: String,
    pub icon: Option<String>,
    pub kind: TreeKind,
}

/// What a row is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeKind {
    Separator,
    Page { slug: String },
    /// `has_page`: choosing the folder opens its own page.
    Folder { path: String, has_page: bool, open: bool },
    Link { href: String },
}

impl TreeRow {
    /// Stable key of the row (none for a separator, which cannot be chosen).
    pub fn key(&self) -> Option<&str> {
        match &self.kind {
            TreeKind::Separator => None,
            TreeKind::Page { slug } => Some(slug),
            TreeKind::Folder { path, .. } => Some(path),
            TreeKind::Link { href } => Some(href),
        }
    }

    /// Whether the row stands for page `slug`.
    pub fn is_page(&self, slug: &str) -> bool {
        match &self.kind {
            TreeKind::Page { slug: own } => own == slug,
            TreeKind::Folder { path, has_page, .. } => *has_page && path == slug,
            TreeKind::Separator | TreeKind::Link { .. } => false,
        }
    }
}

/// A key of the focused tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeKey {
    Up,
    Down,
    Left,
    Right,
    First,
    Last,
}

/// What a key does: move to a row, or open or close a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeMove {
    To(String),
    Toggle(String),
    Stay,
}

/// The visible rows of `nodes` with the folders in `open` unfolded.
pub fn tree_rows(nodes: &[NavNode], open: &HashSet<String>) -> Vec<TreeRow> {
    let mut rows = Vec::new();
    collect(nodes, open, 0, &mut rows);
    rows
}

fn collect(nodes: &[NavNode], open: &HashSet<String>, depth: usize, rows: &mut Vec<TreeRow>) {
    for node in nodes {
        match node {
            NavNode::Separator(label) => rows.push(TreeRow { depth, title: label.clone(), icon: None, kind: TreeKind::Separator }),
            NavNode::Page(page) => rows.push(TreeRow { depth, title: page.title.clone(), icon: page.icon.clone(), kind: TreeKind::Page { slug: page.slug.clone() } }),
            NavNode::Link { title, href } => rows.push(TreeRow { depth, title: title.clone(), icon: None, kind: TreeKind::Link { href: href.clone() } }),
            NavNode::Folder(folder) => {
                let is_open = open.contains(&folder.path);
                let has_children = !folder.children.is_empty();
                let kind = match has_children {
                    true => TreeKind::Folder { path: folder.path.clone(), has_page: folder.has_page, open: is_open },
                    false => TreeKind::Page { slug: folder.path.clone() },
                };
                rows.push(TreeRow { depth, title: folder.title.clone(), icon: folder.icon.clone(), kind });
                if is_open {
                    collect(&folder.children, open, depth + 1, rows);
                }
            }
        }
    }
}

/// The folders around page `slug`, itself included.
pub fn folders_around(slug: &str) -> Vec<String> {
    let mut paths: Vec<String> = slug.match_indices('/').map(|(at, _)| slug[..at].to_string()).collect();
    if !slug.is_empty() {
        paths.push(slug.to_string());
    }
    paths
}

/// What `key` does with the cursor on row `cursor` (a key of [`TreeRow::key`]).
pub fn tree_move(rows: &[TreeRow], cursor: &str, key: TreeKey) -> TreeMove {
    let stops: Vec<usize> = (0..rows.len()).filter(|at| rows[*at].key().is_some()).collect();
    let to = |at: Option<&usize>| at.and_then(|at| rows[*at].key()).map_or(TreeMove::Stay, |key| TreeMove::To(key.to_string()));
    let Some(place) = stops.iter().position(|at| rows[*at].key() == Some(cursor)) else { return to(stops.first()) };
    let row = &rows[stops[place]];
    let parent = || stops[..place].iter().rev().find(|at| rows[**at].depth < row.depth);
    match (key, &row.kind) {
        (TreeKey::Up, _) => to(place.checked_sub(1).and_then(|at| stops.get(at))),
        (TreeKey::Down, _) => to(stops.get(place + 1)),
        (TreeKey::First, _) => to(stops.first()),
        (TreeKey::Last, _) => to(stops.last()),
        (TreeKey::Left, TreeKind::Folder { path, open: true, .. }) => TreeMove::Toggle(path.clone()),
        (TreeKey::Left, _) => to(parent()),
        (TreeKey::Right, TreeKind::Folder { path, open: false, .. }) => TreeMove::Toggle(path.clone()),
        (TreeKey::Right, TreeKind::Folder { open: true, .. }) => to(stops.get(place + 1)),
        (TreeKey::Right, _) => TreeMove::Stay,
    }
}
