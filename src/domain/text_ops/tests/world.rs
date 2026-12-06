//! Text World Theory: builders and propositions extracted, then edited.

use crate::domain::text_ops::lens::world::{text_world, WorldEdits, WorldEntry, WorldKind};

const TEXT: &str = "Yesterday Maria walked to the market in Lisbon with her dog. The sky is grey. She bought bread in 1998.";

fn texts(world: &crate::domain::text_ops::lens::world::TextWorld, kind: WorldKind) -> Vec<String> {
    world.of(kind).map(|entry| entry.text.clone()).collect()
}

#[test]
fn builders_are_found_by_kind() {
    let world = text_world(TEXT, &WorldEdits::default());
    assert_eq!(texts(&world, WorldKind::Time), ["Yesterday", "1998"]);
    assert_eq!(texts(&world, WorldKind::Place), ["market", "Lisbon"]);
    assert_eq!(texts(&world, WorldKind::Enactor), ["Maria", "She"]);
    assert_eq!(texts(&world, WorldKind::Object), ["dog", "sky"]);
}

#[test]
fn propositions_are_the_sentences_that_act() {
    let world = text_world(TEXT, &WorldEdits::default());
    let texts: Vec<&str> = world.propositions.iter().map(|p| p.text.as_str()).collect();
    assert_eq!(texts, ["Yesterday Maria walked to the market in Lisbon with her dog.", "She bought bread in 1998."]);
    assert!(world.propositions.iter().all(|p| p.advancing));
}

#[test]
fn edits_add_remove_and_hold() {
    let mut edits = WorldEdits::default();
    edits.remove(WorldEntry::new(WorldKind::Object, "dog"));
    edits.add(WorldEntry::new(WorldKind::Object, "umbrella"));
    edits.add(WorldEntry::new(WorldKind::Object, "  "));
    edits.toggle_held("She bought bread in 1998.");
    let world = text_world(TEXT, &edits);
    assert_eq!(texts(&world, WorldKind::Object), ["sky", "umbrella"]);
    assert!(!world.propositions[1].advancing);
    edits.add(WorldEntry::new(WorldKind::Object, "Dog"));
    assert!(edits.removed.is_empty(), "adding brings a removed builder back");
    edits.remove(WorldEntry::new(WorldKind::Object, "umbrella"));
    assert!(!edits.added.iter().any(|entry| entry.text == "umbrella") && !edits.removed.iter().any(|entry| entry.text == "umbrella"));
    edits.toggle_held("She bought bread in 1998.");
    assert!(edits.held.is_empty());
}

#[test]
fn kinds_round_trip_their_keys() {
    for kind in WorldKind::ALL {
        assert_eq!(WorldKind::from_key(kind.key()), Some(kind));
    }
    assert_eq!(WorldKind::from_key("weather"), None);
}
