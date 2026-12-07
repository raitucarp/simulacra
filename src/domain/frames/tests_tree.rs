//! The tree tools: their places, parent links walked safely, modes, what agents are told
//! (MECE branches, the 6M bones, one why at a time) and what pieces become.

use super::tree::{ancestors, can_grow, children, depth, root_place, root_region, under, TreePiece};
use super::*;
use crate::domain::PostId;

struct P(PostId, Place);

impl TreePiece for P {
    fn tree_id(&self) -> &PostId {
        &self.0
    }
    fn tree_place(&self) -> &Place {
        &self.1
    }
}

fn p(id: &str, place: Place) -> P {
    P(PostId::new(id), place)
}

fn id(id: &str) -> PostId {
    PostId::new(id)
}

const TOP: Place = Place::Branch { parent: None };

#[test]
fn the_tree_tools_list_their_places() {
    let keys = |tool| regions(tool).iter().map(|region| region.key).collect::<Vec<_>>();
    assert_eq!(keys(ToolKey::IssueTree), ["branch"]);
    assert_eq!(keys(ToolKey::Ishikawa), ["people", "methods", "machines", "materials", "measurements", "environment"]);
    assert_eq!(keys(ToolKey::FirstPrinciples), ["assumption", "rebuild", "why_1", "why_2", "why_3", "why_4", "why_5"]);
    assert_eq!(region_at(ToolKey::Ishikawa, &Place::Lane(3)).map(|r| r.key), Some("materials"));
    assert!([ToolKey::IssueTree, ToolKey::Ishikawa, ToolKey::FirstPrinciples].iter().all(|tool| tool.is_ready() && tool.shape() == Shape::Tree));
    let trees: Vec<ToolKey> = ToolKey::ready_in(Family::Solve).filter(|tool| tool.shape() == Shape::Tree).collect();
    assert_eq!(trees, [ToolKey::Ishikawa, ToolKey::IssueTree, ToolKey::FirstPrinciples]);
}

#[test]
fn a_child_names_its_parent_and_chains_end_in_a_fixed_place() {
    let pieces = [p("a", TOP), p("b", under(id("a"))), p("c", under(id("b"))), p("lost", under(id("gone")))];
    assert_eq!(children(&pieces, &id("a")).map(|piece| piece.0.as_str()).collect::<Vec<_>>(), ["b"]);
    assert_eq!(ancestors(&pieces, &under(id("c"))).iter().map(|piece| piece.0.as_str()).collect::<Vec<_>>(), ["c", "b", "a"]);
    assert_eq!(depth(&pieces, &pieces[2].1), 2);
    assert_eq!(root_place(&pieces, &pieces[2].1), Some(&TOP));
    assert_eq!(root_region(ToolKey::IssueTree, &pieces, &pieces[2].1).map(|r| r.key), Some("branch"));
    assert_eq!(root_place(&pieces, &pieces[3].1), None, "a missing parent is off the tree");
    assert_eq!(place_key(ToolKey::IssueTree, &under(id("a"))), Some("sub_branch"));
    assert_eq!(place_key(ToolKey::Ishikawa, &under(id("a"))), Some("sub_cause"));
    assert_eq!(place_key(ToolKey::Eisenhower, &under(id("a"))), None);
}

#[test]
fn a_loop_of_parents_ends_the_walk_and_is_off_the_tree() {
    let pieces = [p("x", under(id("y"))), p("y", under(id("x")))];
    assert_eq!(ancestors(&pieces, &pieces[0].1).len(), 2);
    assert_eq!(root_place(&pieces, &pieces[0].1), None);
    assert!(!can_grow(ToolKey::IssueTree, &pieces, &pieces[0].1));
}

#[test]
fn only_growing_places_take_children_and_not_too_deep() {
    let pieces = [p("idea", Place::Lane(0)), p("a", TOP)];
    assert!(can_grow(ToolKey::FirstPrinciples, &pieces, &TOP));
    assert!(!can_grow(ToolKey::FirstPrinciples, &pieces, &Place::Lane(0)), "a rebuilt answer does not branch");
    assert!(!can_grow(ToolKey::FirstPrinciples, &pieces, &Place::Step(0)), "five whys is a chain");
    assert!(can_grow(ToolKey::Ishikawa, &pieces, &Place::Lane(5)));
    let mut deep = vec![p("d0", TOP)];
    (1..tree::MAX_DEPTH).for_each(|level| deep.push(p(&format!("d{level}"), under(id(&format!("d{}", level - 1))))));
    assert!(can_grow(ToolKey::IssueTree, &deep, &deep[tree::MAX_DEPTH - 2].1));
    assert!(!can_grow(ToolKey::IssueTree, &deep, &deep[tree::MAX_DEPTH - 1].1));
}

#[test]
fn first_principles_shows_one_mode_at_a_time_and_five_whys_fills_one_why_at_a_time() {
    let mut spec = FrameSpec::new(ToolKey::FirstPrinciples, None);
    assert_eq!(modes(ToolKey::FirstPrinciples), ["principles", "five_whys"]);
    assert_eq!(mode_of(&spec), Some("principles"));
    let shown = |spec: &FrameSpec| regions_in(spec.tool, mode_of(spec)).map(|r| r.key).collect::<Vec<_>>();
    assert_eq!(shown(&spec), ["assumption", "rebuild"]);
    spec.set_setting(MODE, &"five_whys");
    assert_eq!(shown(&spec), ["why_1", "why_2", "why_3", "why_4", "why_5"]);
    let pieces = [p("w1", Place::Step(0)), p("w2", Place::Step(1))];
    assert_eq!(ask_places(spec.tool, mode_of(&spec), &pieces), vec![Place::Step(2)]);
    let full: Vec<P> = (0..5).map(|step| p(&format!("w{step}"), Place::Step(step))).collect();
    assert!(ask_places(spec.tool, Some("five_whys"), &full).is_empty());
    assert_eq!(ask_places(ToolKey::Ishikawa, None, &pieces).len(), 6);
    assert_eq!(region_mode(ToolKey::FirstPrinciples, "why_3"), Some("five_whys"));
    assert_eq!(region_mode(ToolKey::FirstPrinciples, "truth"), Some("principles"), "a truth moves only within its mode");
    assert_eq!(mode_of(&FrameSpec::new(ToolKey::IssueTree, None)), None);
}

#[test]
fn agents_are_told_the_logic_and_the_pieces_around() {
    let pieces = [p("a", TOP), p("b", under(id("a"))), p("w1", Place::Step(0))];
    let text = |of: &PostId| Some(format!("text of {of}"));
    let line = |tool, place: &Place| fill_in_line_with(tool, "Why?", place, &fill_context(place, &pieces, text)).unwrap();
    let sub = line(ToolKey::IssueTree, &under(id("a")));
    assert!(sub.contains("does not overlap") && sub.contains("It goes under \"text of a\"") && sub.contains("Already there") && sub.contains("\"text of b\""), "{sub}");
    let why = line(ToolKey::FirstPrinciples, &Place::Step(1));
    assert!(why.contains("asked of the step before") && why.contains("The step before says: \"text of w1\""), "{why}");
    let bone = line(ToolKey::Ishikawa, &Place::Lane(2));
    assert!(bone.contains("machines") && bone.contains("people, methods, machines, materials, measurements, environment"), "{bone}");
    assert!(!fill_in_line(ToolKey::Ishikawa, "Why?", &Place::Lane(0)).unwrap().contains("Already there"));
}

#[test]
fn causes_branches_whys_and_new_answers_become_to_dos() {
    let todo = Some(PieceOutput::Todo { due: None });
    assert_eq!(output_of(ToolKey::IssueTree, &under(id("a"))), todo);
    assert_eq!(output_of(ToolKey::Ishikawa, &Place::Lane(4)), todo);
    assert_eq!(output_of(ToolKey::Ishikawa, &under(id("a"))), todo);
    assert_eq!(output_of(ToolKey::FirstPrinciples, &Place::Step(4)), todo);
    assert_eq!(output_of(ToolKey::FirstPrinciples, &Place::Lane(0)), todo);
    assert_eq!(output_of(ToolKey::FirstPrinciples, &TOP), None, "an assumption is to be tested, not done");
}
