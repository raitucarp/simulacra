//! Tree boards in the UI: which layout each tree tool takes, the fishbone's two sides, folded
//! and deep branches, the tray keeping only pieces off the tree, the mode words and the child
//! words in every language, and the app menu listing tools by family.

use super::board::{BoardView, PieceView};
use super::branch::shown_children;
use super::fishbone::sides;
use super::tree::{layout, Layout};
use crate::domain::frames::tree::{child_key, holds, under, MAX_DEPTH};
use crate::domain::frames::{modes, regions, Place, ToolKey};
use crate::domain::PostId;
use crate::i18n::Language;
use std::collections::HashSet;
use std::rc::Rc;

fn piece(id: &str, place: Place) -> PieceView {
    PieceView { id: PostId::new(id), place, text: id.to_string(), author: "Sam".into(), linked: false, output: None }
}

fn board(tool: ToolKey, pieces: Vec<PieceView>, collapsed: &HashSet<PostId>) -> BoardView<'_> {
    BoardView { frame: PostId::new("frame"), tool, question: "Why?".into(), spec: Box::leak(Box::new(crate::domain::frames::FrameSpec::new(tool, None))), pieces, selected: None, writing: None, mode: None, collapsed, can_ask: true, map: Default::default(), on_event: Rc::new(|_, _, _| {}) }
}

fn has(key: &str) -> bool {
    Language::ALL.iter().all(|language| crate::_rust_i18n_try_translate(language.code(), key).is_some())
}

#[test]
fn each_tree_tool_takes_its_layout() {
    assert_eq!(layout(ToolKey::Ishikawa, None), Layout::Fishbone);
    assert_eq!(layout(ToolKey::IssueTree, None), Layout::Branches);
    assert_eq!(layout(ToolKey::FirstPrinciples, Some("principles")), Layout::Branches);
    assert_eq!(layout(ToolKey::FirstPrinciples, Some("five_whys")), Layout::Chain);
}

#[test]
fn the_fishbone_has_three_bones_above_the_spine_and_three_below() {
    let (top, bottom) = sides(regions(ToolKey::Ishikawa));
    assert_eq!(top.iter().map(|r| r.key).collect::<Vec<_>>(), ["people", "methods", "machines"]);
    assert_eq!(bottom.iter().map(|r| r.key).collect::<Vec<_>>(), ["materials", "measurements", "environment"]);
}

#[test]
fn folded_and_too_deep_branches_hide_their_children_but_count_them() {
    let top = Place::Branch { parent: None };
    let pieces = vec![piece("a", top.clone()), piece("b", under(PostId::new("a"))), piece("c", under(PostId::new("a")))];
    let none = HashSet::new();
    let open = board(ToolKey::IssueTree, pieces, &none);
    let ids = |shown: Vec<&PieceView>| shown.into_iter().map(|p| p.id.as_str().to_string()).collect::<Vec<_>>();
    let (shown, count) = shown_children(&open.pieces[0], &open, 0);
    assert_eq!((ids(shown), count), (vec!["b".to_string(), "c".to_string()], 2));
    assert_eq!(shown_children(&open.pieces[0], &open, MAX_DEPTH).1, 0, "nothing is drawn past the deepest level");
    let folded: HashSet<PostId> = [PostId::new("a")].into();
    let closed = board(ToolKey::IssueTree, open.pieces.clone(), &folded);
    assert_eq!(shown_children(&closed.pieces[0], &closed, 0), (Vec::new(), 2));
}

#[test]
fn only_pieces_off_the_tree_go_to_the_tray() {
    let pieces = [piece("bone", Place::Lane(2)), piece("deeper", under(PostId::new("bone"))), piece("orphan", under(PostId::new("gone")))];
    let on: Vec<bool> = pieces.iter().map(|p| holds(ToolKey::Ishikawa, &pieces, &p.place)).collect();
    assert_eq!(on, [true, true, false]);
}

#[test]
fn every_tree_child_and_mode_is_worded_in_every_language() {
    for tool in [ToolKey::IssueTree, ToolKey::Ishikawa, ToolKey::FirstPrinciples] {
        let child = child_key(tool).expect("a child key");
        assert!(has(&format!("frames.tool.{}.place.{child}.name", tool.key())) && has(&format!("frames.tool.{}.place.{child}.hint", tool.key())), "{tool:?}");
        for mode in modes(tool) {
            assert!(has(&format!("frames.tool.{}.mode.{mode}.name", tool.key())) && has(&format!("frames.tool.{}.mode.{mode}.hint", tool.key())), "{tool:?} {mode}");
        }
    }
    assert!(["root", "problem", "head", "add_under", "ask_under", "fold", "unfold"].iter().all(|key| has(&format!("frames.tree.{key}"))));
    assert!(has("frames.notice.complete"));
}

#[test]
fn the_app_menu_lists_the_tools_by_family() {
    let spec = crate::ui::features::title_bar::app_menu_spec(true);
    for (command, tool) in super::commands::TOOL_COMMANDS {
        assert!(spec.reaches(&format!("{}{}", crate::ui::menus::COMMAND_PREFIX, command.wire_key())), "{tool:?}");
    }
    assert!(super::commands::TOOL_COMMANDS.len() >= 4);
}
