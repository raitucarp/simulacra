//! Every page of the docs: what each is called, the tree, the reading order and breadcrumbs.
//! Built once, on the first use; a page's body is parsed when it is first opened.

use super::bundle;
use super::frontmatter;
use super::link::{resolve, LinkTarget};
use super::meta::PageMeta;
use super::page::Page;
use super::tree::{self, NavNode};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

const PAGE_EXT: &str = ".mdx";
const INDEX: &str = "index";

/// The whole documentation.
#[derive(Debug)]
pub struct Library {
    pages: BTreeMap<String, PageMeta>,
    tree: Vec<NavNode>,
    /// Slugs in reading order.
    order: Vec<String>,
    parsed: Mutex<HashMap<String, Arc<Page>>>,
}

/// The docs of this build.
pub fn library() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(Library::load)
}

/// `guides/shell/index.mdx` as `(guides/shell, true)`.
fn slug_of(file: &str) -> (String, bool) {
    let path = file.strip_suffix(PAGE_EXT).unwrap_or(file);
    match path.strip_suffix(INDEX) {
        Some(folder) if folder.is_empty() || folder.ends_with('/') => (folder.trim_end_matches('/').to_string(), true),
        _ => (path.to_string(), false),
    }
}

impl Library {
    fn load() -> Self {
        let metas = bundle::page_files().into_iter().filter_map(|file| {
            let source = bundle::text(&file)?;
            let matter = frontmatter::split(&source).0;
            let (slug, is_folder) = slug_of(&file);
            let meta = PageMeta { slug: slug.clone(), file, title: matter.title, description: matter.description, icon: matter.icon, level: matter.level, illustration: matter.illustration, is_folder };
            Some((slug, meta))
        });
        let pages: BTreeMap<String, PageMeta> = metas.collect();
        let tree = tree::build(&pages);
        let mut order = Vec::new();
        collect_order(&tree, &mut order);
        Self { pages, tree, order, parsed: Mutex::default() }
    }

    /// Every page, by slug.
    pub fn pages(&self) -> impl Iterator<Item = &PageMeta> {
        self.pages.values()
    }

    pub fn tree(&self) -> &[NavNode] {
        &self.tree
    }

    /// Slugs in reading order.
    pub fn order(&self) -> &[String] {
        &self.order
    }

    pub fn meta(&self, slug: &str) -> Option<&PageMeta> {
        self.pages.get(slug)
    }

    /// Page `slug`, parsed.
    pub fn page(&self, slug: &str) -> Option<Arc<Page>> {
        let meta = self.pages.get(slug)?;
        let mut parsed = self.parsed.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(page) = parsed.get(slug) {
            return Some(Arc::clone(page));
        }
        let mut page = Page::parse(slug, &bundle::text(&meta.file)?, cfg!(target_os = "macos"));
        page.fill_cards(|href| self.page_at(slug, href));
        let page = Arc::new(page);
        parsed.insert(slug.to_string(), Arc::clone(&page));
        Some(page)
    }

    /// The page `href`, written on page `from`, leads to.
    fn page_at(&self, from: &str, href: &str) -> Option<&PageMeta> {
        match resolve(self, from, href) {
            LinkTarget::Page { slug, .. } => self.meta(&slug),
            LinkTarget::External(_) | LinkTarget::Missing(_) => None,
        }
    }

    /// The pages before and after `slug` in reading order.
    pub fn neighbours(&self, slug: &str) -> (Option<&PageMeta>, Option<&PageMeta>) {
        let Some(at) = self.order.iter().position(|found| found == slug) else { return (None, None) };
        let page = |at: usize| self.order.get(at).and_then(|slug| self.meta(slug));
        (at.checked_sub(1).and_then(page), page(at + 1))
    }

    /// The folders around `slug`, outermost first, as `(slug of the folder's page, title)`.
    pub fn breadcrumbs(&self, slug: &str) -> Vec<(Option<String>, String)> {
        let mut trail = Vec::new();
        find_trail(&self.tree, slug, &mut trail);
        trail
    }
}

fn collect_order(nodes: &[NavNode], order: &mut Vec<String>) {
    for node in nodes {
        match node {
            NavNode::Page(page) => order.push(page.slug.clone()),
            NavNode::Folder(folder) => {
                if folder.has_page {
                    order.push(folder.path.clone());
                }
                collect_order(&folder.children, order);
            }
            NavNode::Separator(_) | NavNode::Link { .. } => {}
        }
    }
}

/// Fills `trail` with the folders leading to `slug`; `false` when it is not under `nodes`.
fn find_trail(nodes: &[NavNode], slug: &str, trail: &mut Vec<(Option<String>, String)>) -> bool {
    nodes.iter().any(|node| match node {
        NavNode::Page(page) => page.slug == slug,
        NavNode::Folder(folder) if folder.has_page && folder.path == slug => true,
        NavNode::Folder(folder) => {
            trail.push((folder.has_page.then(|| folder.path.clone()), folder.title.clone()));
            let found = find_trail(&folder.children, slug, trail);
            if !found {
                trail.pop();
            }
            found
        }
        NavNode::Separator(_) | NavNode::Link { .. } => false,
    })
}
