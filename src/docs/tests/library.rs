//! The tree, reading order, breadcrumbs and links of the real pages.

use crate::docs::learn::LearnTopic;
use crate::docs::library::library;
use crate::docs::link::{resolve, LinkTarget};
use crate::docs::tree::NavNode;
use std::collections::BTreeSet;

fn walk<'a>(nodes: &'a [NavNode], out: &mut Vec<&'a NavNode>) {
    for node in nodes {
        out.push(node);
        if let NavNode::Folder(folder) = node {
            walk(&folder.children, out);
        }
    }
}

#[test]
fn every_page_is_in_the_tree_once() {
    let order = library().order();
    let listed: BTreeSet<&String> = order.iter().collect();
    assert_eq!(listed.len(), order.len(), "a page is in the tree twice");
    let missing: Vec<&str> = library().pages().filter(|meta| !listed.contains(&meta.slug)).map(|meta| meta.file.as_str()).collect();
    assert!(missing.is_empty(), "not reachable from any meta.json: {missing:?}");
    assert_eq!(order.first().map(String::as_str), Some(""), "the home page comes first");
}

#[test]
fn the_tree_keeps_the_site_s_groups_and_order() {
    let top: Vec<String> = library()
        .tree()
        .iter()
        .map(|node| match node {
            NavNode::Separator(label) => format!("-- {label}"),
            NavNode::Page(page) => page.slug.clone(),
            NavNode::Folder(folder) => folder.path.clone(),
            NavNode::Link { href, .. } => href.clone(),
        })
        .collect();
    let at = |name: &str| top.iter().position(|entry| entry == name).unwrap_or_else(|| panic!("{name} is not in {top:?}"));
    assert!(at("-- Start here") < at("getting-started") && at("getting-started") < at("guides") && at("guides") < at("reference"));
}

#[test]
fn every_meta_entry_stands_for_something() {
    let mut nodes = Vec::new();
    walk(library().tree(), &mut nodes);
    for node in nodes {
        match node {
            NavNode::Folder(folder) => assert!(folder.has_page || !folder.children.is_empty(), "{} is empty", folder.path),
            NavNode::Link { href, .. } => assert!(matches!(resolve(library(), "", href), LinkTarget::Page { .. } | LinkTarget::External(_)), "{href}"),
            NavNode::Page(page) => assert!(!page.title.is_empty(), "{}", page.slug),
            NavNode::Separator(label) => assert!(!label.is_empty()),
        }
    }
}

#[test]
fn neighbours_follow_the_tree_and_breadcrumbs_lead_down_it() {
    let order = library().order();
    for (at, slug) in order.iter().enumerate() {
        let (before, after) = library().neighbours(slug);
        assert_eq!(before.map(|meta| &meta.slug), at.checked_sub(1).map(|at| &order[at]));
        assert_eq!(after.map(|meta| &meta.slug), order.get(at + 1));
    }
    let trail: Vec<String> = library().breadcrumbs("guides/agents/forge/voice").into_iter().map(|(slug, _)| slug.unwrap_or_default()).collect();
    assert_eq!(trail, vec!["guides", "guides/agents", "guides/agents/forge"]);
    assert!(library().breadcrumbs("").is_empty());
}

#[test]
fn every_internal_link_resolves_to_a_page_and_anchor_of_the_bundle() {
    let mut broken = Vec::new();
    for meta in library().pages() {
        let page = library().page(&meta.slug).expect("a page");
        for href in &page.links {
            match resolve(library(), &meta.slug, href) {
                LinkTarget::External(_) => {}
                LinkTarget::Missing(_) => broken.push(format!("{}: {href}", meta.file)),
                LinkTarget::Page { slug, anchor } => {
                    let target = library().page(&slug).expect("a page");
                    if !target.has_anchor(anchor.as_deref().unwrap_or_default()) {
                        broken.push(format!("{}: {href} (no such section)", meta.file));
                    }
                }
            }
        }
    }
    assert!(broken.is_empty(), "{} broken links:\n{}", broken.len(), broken.join("\n"));
}

#[test]
fn links_resolve_absolute_relative_and_outside() {
    let to = |from: &str, href: &str| resolve(library(), from, href);
    let page = |slug: &str, anchor: Option<&str>| LinkTarget::Page { slug: slug.into(), anchor: anchor.map(Into::into) };
    assert_eq!(to("guides/shell/keyboard", "/docs"), page("", None));
    assert_eq!(to("guides/shell/keyboard", "/docs/guides/shell/"), page("guides/shell", None));
    assert_eq!(to("guides/shell/keyboard", "#where-a-shortcut-works"), page("guides/shell/keyboard", Some("where-a-shortcut-works")));
    assert_eq!(to("guides/shell/keyboard", "./sidebars#x"), page("guides/shell/sidebars", Some("x")));
    assert_eq!(to("guides/shell", "sidebars.mdx"), page("guides/shell/sidebars", None));
    assert_eq!(to("guides/shell/keyboard", "../networks"), page("guides/networks", None));
    assert_eq!(to("", "https://rustup.rs"), LinkTarget::External("https://rustup.rs".into()));
    assert!(matches!(to("", "/docs/nowhere"), LinkTarget::Missing(_)));
}

#[test]
fn every_learn_more_link_opens_a_page_that_exists() {
    assert!(LearnTopic::ALL.len() >= 20);
    for topic in LearnTopic::ALL {
        let page = library().page(topic.slug()).unwrap_or_else(|| panic!("{topic:?} opens {}, which does not exist", topic.target()));
        assert!(page.has_anchor(topic.anchor().unwrap_or_default()), "{topic:?}: no section {:?}", topic.anchor());
    }
    let keys: BTreeSet<String> = LearnTopic::ALL.iter().map(|topic| topic.key()).collect();
    assert_eq!(keys.len(), LearnTopic::ALL.len());
}
