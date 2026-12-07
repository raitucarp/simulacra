//! The table view of a set of posts (a collection, a search's results): one row per post, one
//! column per property key, each cell the posts that key points at. Columns can be picked,
//! the rows sorted by a column (by the title of its first target) and filtered by one.

use super::all_properties;
use crate::domain::{Post, PostId};
use std::cmp::Ordering;
use std::collections::HashMap;

/// Columns shown until the user picks some.
pub const DEFAULT_COLUMNS: usize = 4;

/// A key used by the posts, and by how many of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableColumn {
    pub key: String,
    pub uses: usize,
}

/// Sorting by a column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableSort {
    pub key: String,
    pub descending: bool,
}

/// Keeping the rows whose column `key` has a target whose title holds every one of `words`
/// (any target when there are none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableFilter {
    pub key: String,
    pub words: String,
}

/// What the user chose: the columns (empty: the most used ones), the sort and the filter.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TableSpec {
    pub columns: Vec<String>,
    pub sort: Option<TableSort>,
    pub filter: Option<TableFilter>,
}

impl TableSpec {
    /// The spec with column `key` shown, or hidden when it is shown (starting from `shown`).
    #[must_use]
    pub fn toggled_column(&self, key: &str, shown: &[String]) -> Self {
        let mut columns = shown.to_vec();
        match columns.iter().position(|column| column == key) {
            Some(at) => drop(columns.remove(at)),
            None => columns.push(key.to_string()),
        }
        Self { columns, ..self.clone() }
    }

    /// The next sort of column `key`: ascending, then descending, then none.
    #[must_use]
    pub fn sorted_by(&self, key: &str) -> Self {
        let sort = match &self.sort {
            Some(sort) if sort.key == key && !sort.descending => Some(TableSort { key: key.to_string(), descending: true }),
            Some(sort) if sort.key == key => None,
            _ => Some(TableSort { key: key.to_string(), descending: false }),
        };
        Self { sort, ..self.clone() }
    }

    /// The spec keeping only rows with a value in column `key`, or no longer filtering by it.
    #[must_use]
    pub fn filtered_by(&self, key: &str) -> Self {
        let filter = match &self.filter {
            Some(filter) if filter.key == key => None,
            _ => Some(TableFilter { key: key.to_string(), words: String::new() }),
        };
        Self { filter, ..self.clone() }
    }
}

/// One post and its cells, one per column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableRow {
    pub post: PostId,
    pub cells: Vec<Vec<PostId>>,
}

/// The table as shown.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PropertyTable {
    /// Every key the posts use, the most used first.
    pub available: Vec<TableColumn>,
    pub columns: Vec<String>,
    pub rows: Vec<TableRow>,
}

/// Every key `posts` use, the most used first (ties by name).
pub fn available_columns(posts: &[&Post]) -> Vec<TableColumn> {
    let mut uses: HashMap<&str, usize> = HashMap::new();
    for post in posts {
        let mut keys: Vec<&str> = all_properties(post).map(|property| property.key.as_str()).collect();
        keys.sort_unstable();
        keys.dedup();
        keys.into_iter().for_each(|key| *uses.entry(key).or_default() += 1);
    }
    let mut columns: Vec<TableColumn> = uses.into_iter().map(|(key, uses)| TableColumn { key: key.to_string(), uses }).collect();
    columns.sort_by(|a, b| b.uses.cmp(&a.uses).then_with(|| a.key.cmp(&b.key)));
    columns
}

fn cell(post: &Post, key: &str) -> Vec<PostId> {
    all_properties(post).filter(|property| property.key == key).map(|property| property.value.clone()).collect()
}

fn holds_words(cell: &[PostId], words: &str, title: &impl Fn(&PostId) -> String) -> bool {
    let words: Vec<String> = words.split_whitespace().map(str::to_lowercase).collect();
    !cell.is_empty() && (words.is_empty() || cell.iter().any(|target| words.iter().all(|word| title(target).to_lowercase().contains(word))))
}

/// The table of `posts` as `spec` asks, titles of the targets read through `title`.
pub fn build_table(posts: &[&Post], spec: &TableSpec, title: impl Fn(&PostId) -> String) -> PropertyTable {
    let available = available_columns(posts);
    let columns: Vec<String> = if spec.columns.is_empty() { available.iter().take(DEFAULT_COLUMNS).map(|column| column.key.clone()).collect() } else { spec.columns.clone() };
    let kept = posts.iter().filter(|post| spec.filter.as_ref().is_none_or(|filter| holds_words(&cell(post, &filter.key), &filter.words, &title)));
    let mut rows: Vec<TableRow> = kept.map(|post| TableRow { post: post.id.clone(), cells: columns.iter().map(|key| cell(post, key)).collect() }).collect();
    if let Some(sort) = &spec.sort {
        let at = columns.iter().position(|key| key == &sort.key);
        let first = |row: &TableRow| at.and_then(|at| row.cells[at].first()).map(|target| title(target).to_lowercase());
        rows.sort_by(|a, b| match (first(a), first(b)) {
            (Some(x), Some(y)) if sort.descending => y.cmp(&x),
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        });
    }
    PropertyTable { available, columns, rows }
}
