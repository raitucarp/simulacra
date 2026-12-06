//! Frames in the UI: the menu tree holds every tool once in short levels, every ready tool has
//! its command, its pictures and its words in every language.

use super::commands::{tool_of, TOOL_COMMANDS};
use super::menus::{Node, TREE};
use crate::domain::frames::{regions, Family, ToolKey, READY};
use crate::i18n::Language;
use std::path::Path;

/// Most entries a menu level shows.
const LEVEL_MAX: usize = 5;

fn collect(nodes: &[Node], tools: &mut Vec<ToolKey>) {
    assert!(!nodes.is_empty() && nodes.len() <= LEVEL_MAX, "a level of {} entries", nodes.len());
    for node in nodes {
        match node {
            Node::Tool(tool) => tools.push(*tool),
            Node::Group(_, inner) => collect(inner, tools),
        }
    }
}

fn has(key: &str) -> bool {
    Language::ALL.iter().all(|language| crate::_rust_i18n_try_translate(language.code(), key).is_some())
}

#[test]
fn the_menu_tree_holds_every_tool_once_by_its_family_in_short_levels() {
    assert!(TREE.len() <= LEVEL_MAX);
    let mut all = Vec::new();
    for (family, nodes) in TREE {
        let mut tools = Vec::new();
        collect(nodes, &mut tools);
        assert!(tools.iter().all(|tool| tool.family() == family), "{family:?}: {tools:?}");
        all.extend(tools);
    }
    all.sort_by_key(|tool| tool.key());
    let mut every: Vec<ToolKey> = ToolKey::ALL.to_vec();
    every.sort_by_key(|tool| tool.key());
    assert_eq!(all, every);
}

#[test]
fn every_ready_tool_has_its_command_pictures_and_words() {
    for tool in READY {
        let command = TOOL_COMMANDS.iter().find(|(_, of)| of == tool).map(|(id, _)| *id).expect("a palette command");
        assert_eq!(tool_of(command), Some(*tool));
        assert!(Path::new("assets").join(super::art::tool_art(*tool).path()).is_file(), "{tool:?} card");
        for region in regions(*tool) {
            assert!(Path::new("assets").join(super::art::region_art(*tool, &region.place).expect("a part picture").path()).is_file(), "{tool:?} {}", region.key);
            assert!(has(&format!("frames.tool.{}.place.{}.name", tool.key(), region.key)) && has(&format!("frames.tool.{}.place.{}.hint", tool.key(), region.key)));
        }
    }
}

#[test]
fn every_tool_and_family_is_named_in_every_language() {
    for tool in ToolKey::ALL {
        assert!(has(&format!("frames.tool.{}.name", tool.key())) && has(&format!("frames.tool.{}.blurb", tool.key())), "{tool:?}");
    }
    assert!(Family::ALL.iter().all(|family| has(&format!("frames.family.{}", family.key()))));
}
