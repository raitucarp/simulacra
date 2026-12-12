//! Arranging the chain: order, nesting, roles, pins, separators and interludes.

use super::{id, spec};
use crate::domain::data::history::SemVer;
use crate::domain::publish::chain::{normalize, subtree, MAX_DEPTH};
use crate::domain::publish::spec::{ChainEntry, EntryItem, EntryRole, PublicationSpec};

fn ids(spec: &PublicationSpec) -> Vec<String> {
    spec.entries.iter().map(|e| match &e.item {
        EntryItem::Post { id, .. } => id.to_string(),
        EntryItem::Separator => "--".to_string(),
        EntryItem::Note { text } => text.clone(),
    }).collect()
}

fn depths(spec: &PublicationSpec) -> Vec<u8> {
    spec.entries.iter().map(|e| e.depth).collect()
}

fn flat(names: &[&str]) -> PublicationSpec {
    let mut spec = PublicationSpec::titled("T", "en");
    spec.add_posts(names.iter().map(|n| id(n)));
    spec
}

#[test]
fn adding_skips_posts_already_in_the_chain() {
    let mut spec = flat(&["a", "b"]);
    assert!(!spec.add_post(id("a")));
    assert_eq!(spec.add_posts([id("b"), id("c"), id("d")]), 2);
    assert_eq!(ids(&spec), ["a", "b", "c", "d"]);
    assert_eq!(spec.post_ids().len(), 4);
}

#[test]
fn moving_a_part_moves_what_is_nested_under_it() {
    let mut spec = spec();
    assert_eq!(subtree(&spec.entries, 1), 1..4);
    assert!(spec.move_entry(1, 6));
    assert_eq!(ids(&spec), ["p3", "--", "A pause, then *more*.", "Part one", "p1", "p2"]);
    assert_eq!(depths(&spec), [0, 0, 0, 0, 1, 1]);
    assert!(!spec.move_entry(3, 4), "into its own block");
    assert!(spec.move_entry(3, 0));
    assert_eq!(ids(&spec)[..3], ["Part one", "p1", "p2"]);
}

#[test]
fn moving_up_and_down_one_entry() {
    let mut spec = flat(&["a", "b", "c"]);
    assert!(spec.move_entry(2, 0));
    assert_eq!(ids(&spec), ["c", "a", "b"]);
    assert!(spec.move_entry(0, 3));
    assert_eq!(ids(&spec), ["a", "b", "c"]);
}

#[test]
fn indenting_is_bounded_by_the_entry_above_and_the_deepest_level() {
    let mut spec = flat(&["a", "b", "c", "d"]);
    assert!(!spec.indent(0), "the first entry stays at the top");
    assert!(spec.indent(1));
    assert!(!spec.indent(1), "at most one under the entry above");
    assert!(spec.indent(2) && spec.indent(2));
    assert!(spec.indent(3) && spec.indent(3));
    assert!(!spec.indent(3), "never deeper than {MAX_DEPTH}");
    assert_eq!(depths(&spec), [0, 1, 2, 2]);
    assert!(spec.outdent(1), "takes its nested entries along");
    assert_eq!(depths(&spec), [0, 0, 1, 1]);
    assert!(!spec.outdent(0));
}

#[test]
fn normalizing_clamps_depths_that_jump() {
    let mut entries: Vec<ChainEntry> = ["a", "b", "c"].iter().map(|n| ChainEntry::post(id(n))).collect();
    entries[0].depth = 2;
    entries[2].depth = 2;
    normalize(&mut entries);
    assert_eq!(entries.iter().map(|e| e.depth).collect::<Vec<_>>(), [0, 0, 1]);
}

#[test]
fn removing_lifts_what_was_nested_under_it() {
    let mut spec = spec();
    let removed = spec.remove(1).expect("the part");
    assert_eq!(removed.role, EntryRole::Part);
    assert_eq!(ids(&spec)[1..3], ["p1", "p2"]);
    assert_eq!(depths(&spec)[1..3], [0, 0]);
    assert!(spec.remove(42).is_none());
}

#[test]
fn separators_interludes_and_roles() {
    let mut spec = flat(&["a", "b"]);
    spec.add_separator(Some(0));
    spec.add_interlude(None, "  Breathe.  ");
    spec.set_role(0, EntryRole::FrontMatter);
    assert_eq!(ids(&spec), ["a", "--", "b", "Breathe."]);
    assert_eq!(spec.entries[0].role, EntryRole::FrontMatter);
    assert_eq!(spec.entries[3].role, EntryRole::Interlude);
}

#[test]
fn numbers_follow_the_outline() {
    let mut spec = spec();
    spec.entries[1].item = EntryItem::Post { id: id("p9"), version: None };
    assert_eq!(spec.numbers(), [None, Some("1".into()), Some("1.1".into()), Some("1.2".into()), None, None]);
}

#[test]
fn pinning_sets_and_clears_a_version() {
    let mut spec = spec();
    spec.pin(2, Some(SemVer::new(2, 0, 0)));
    assert_eq!(spec.entries[2].item, EntryItem::Post { id: id("p1"), version: Some(SemVer::new(2, 0, 0)) });
    spec.pin(2, None);
    assert_eq!(spec.entries[2].item, EntryItem::Post { id: id("p1"), version: None });
    spec.pin(4, Some(SemVer::ORIGINAL));
    assert_eq!(spec.entries[4].item, EntryItem::Separator, "only posts are pinned");
}

#[test]
fn the_spec_round_trips_through_json() {
    let spec = spec();
    let json = serde_json::to_string(&spec).expect("json");
    assert!(json.contains("\"front_matter\"") || json.contains("\"epigraph\""));
    assert_eq!(serde_json::from_str::<PublicationSpec>(&json).expect("read back"), spec);
    assert_eq!(serde_json::from_str::<PublicationSpec>("{}").expect("empty"), PublicationSpec::default());
}

/// P15: Move up / Move down, the keyboard's way to reorder the outline.
#[test]
fn move_up_and_down_step_past_a_whole_neighbour_block() {
    let mut spec = flat(&["a", "b", "c"]);
    assert!(!spec.move_up(0), "the first entry stays");
    assert!(spec.move_up(2));
    assert_eq!(ids(&spec), ["a", "c", "b"]);
    assert!(spec.move_down(0));
    assert_eq!(ids(&spec), ["c", "a", "b"]);
    assert!(!spec.move_down(2), "the last entry stays");
    let mut spec = flat(&["a", "b", "c"]);
    assert!(spec.indent(1));
    assert!(spec.move_down(0), "a moves with b nested under it");
    assert_eq!((ids(&spec), depths(&spec)), (vec!["c".to_string(), "a".to_string(), "b".to_string()], vec![0, 0, 1]));
    assert!(spec.move_up(1));
    assert_eq!(ids(&spec), ["a", "b", "c"]);
    use crate::domain::publish::chain_steps::step_targets;
    assert_eq!(step_targets(&[0, 1, 0], 0), (None, Some(1)), "a and b move below c: a starts at 1");
    assert_eq!(step_targets(&[0, 1, 0], 2), (Some(0), None));
    assert_eq!(step_targets(&[0, 1, 1], 2), (Some(1), None), "a nested entry moves among its siblings");
}
