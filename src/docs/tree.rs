//! The navigation tree, as the site builds it from the `meta.json` files: a folder's pages in
//! the order its `pages` names them, with labelled separators and links between them.

use super::bundle;
use super::library::PageMeta;
use serde::Deserialize;
use std::collections::BTreeMap;

const META_FILE: &str = "meta.json";
const INDEX: &str = "index";
/// Entry standing for every page not named.
const REST: &str = "...";
const SEPARATOR: &str = "---";
/// Prefix of an entry left out of the rest.
const EXCLUDED: char = '!';

/// One entry of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NavNode {
    Separator(String),
    Page(NavPage),
    Folder(NavFolder),
    /// A link to a page kept elsewhere.
    Link { title: String, href: String },
}

/// A page of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavPage {
    pub slug: String,
    pub title: String,
    pub icon: Option<String>,
}

/// A folder: its own page (`index.mdx`, when it has one) and what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavFolder {
    /// The folder's path (`guides/shell`), also its page's slug.
    pub path: String,
    pub has_page: bool,
    pub title: String,
    pub icon: Option<String>,
    pub children: Vec<NavNode>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Meta {
    title: Option<String>,
    icon: Option<String>,
    pages: Option<Vec<String>>,
}

type Pages = BTreeMap<String, PageMeta>;

/// The tree over `pages` (by slug), read from the embedded `meta.json` files.
pub fn build(pages: &Pages) -> Vec<NavNode> {
    folder_children("", &meta_of(""), pages)
}

fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() { name.to_string() } else { format!("{folder}/{name}") }
}

fn meta_of(folder: &str) -> Meta {
    bundle::text(&join(folder, META_FILE)).and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
}

/// The names directly inside `folder`: pages, then folders, each in order.
fn names_in(folder: &str, pages: &Pages) -> Vec<String> {
    let prefix = if folder.is_empty() { String::new() } else { format!("{folder}/") };
    let inside = pages.keys().filter(|slug| *slug != folder).filter_map(|slug| slug.strip_prefix(prefix.as_str()));
    let mut names: Vec<String> = inside.map(|rest| rest.split('/').next().unwrap_or_default().to_string()).collect();
    names.dedup();
    names.retain(|name| !name.is_empty());
    names
}

fn folder_children(folder: &str, meta: &Meta, pages: &Pages) -> Vec<NavNode> {
    let Some(entries) = &meta.pages else {
        return names_in(folder, pages).iter().filter_map(|name| named(folder, name, pages)).collect();
    };
    let mut nodes = Vec::new();
    for entry in entries {
        if entry == REST {
            let rest = names_in(folder, pages).into_iter().filter(|name| !mentions(entries, name));
            nodes.extend(rest.filter_map(|name| named(folder, &name, pages)));
        } else if let Some(node) = entry_node(folder, entry, pages) {
            nodes.push(node);
        }
    }
    nodes
}

fn mentions(entries: &[String], name: &str) -> bool {
    entries.iter().any(|entry| entry.trim_start_matches(EXCLUDED) == name)
}

/// The node an entry of `pages` stands for.
fn entry_node(folder: &str, entry: &str, pages: &Pages) -> Option<NavNode> {
    if let Some(label) = entry.strip_prefix(SEPARATOR).and_then(|rest| rest.strip_suffix(SEPARATOR)) {
        return Some(NavNode::Separator(label.trim().to_string()));
    }
    if let Some((title, href)) = entry.strip_prefix('[').and_then(|rest| rest.strip_suffix(')')).and_then(|rest| rest.split_once("](")) {
        return Some(NavNode::Link { title: title.to_string(), href: href.to_string() });
    }
    named(folder, entry, pages)
}

/// The page or folder called `name` inside `folder`.
fn named(folder: &str, name: &str, pages: &Pages) -> Option<NavNode> {
    if name.starts_with(EXCLUDED) {
        return None;
    }
    let path = if name == INDEX { folder.to_string() } else { join(folder, name) };
    let has_children = name != INDEX && pages.keys().any(|slug| slug.starts_with(&format!("{path}/")));
    let page = pages.get(&path);
    if has_children || page.is_some_and(|page| page.is_folder && name != INDEX) {
        return Some(NavNode::Folder(nav_folder(path, page, pages)));
    }
    page.map(|page| NavNode::Page(NavPage { slug: page.slug.clone(), title: page.title.clone(), icon: page.icon.clone() }))
}

fn nav_folder(path: String, page: Option<&PageMeta>, pages: &Pages) -> NavFolder {
    let meta = meta_of(&path);
    let children = folder_children(&path, &meta, pages);
    let title = meta.title.or_else(|| page.map(|page| page.title.clone())).unwrap_or_else(|| path.clone());
    NavFolder { has_page: page.is_some(), icon: meta.icon.or_else(|| page.and_then(|page| page.icon.clone())), title, children, path }
}
