//! U-02: one saved draft per place, capped, read back leniently.

use super::{DraftPlace, DraftShelf, MAX_SAVED_DRAFTS};
use crate::domain::PostId;
use jiff::Timestamp;
use serde_json::json;

fn at(second: i64) -> Timestamp {
    Timestamp::from_second(1_800_000_000 + second).expect("a time")
}

#[test]
fn a_place_keeps_one_draft_and_the_newest_wins() {
    let mut shelf = DraftShelf::default();
    shelf.put(DraftPlace::Thread, json!("first"), at(1));
    shelf.put(DraftPlace::Reply(PostId::new("p1")), json!("a reply"), at(2));
    shelf.put(DraftPlace::Thread, json!("second"), at(3));
    assert_eq!(shelf.len(), 2);
    assert_eq!(shelf.get(&DraftPlace::Thread).map(|draft| draft.body.clone()), Some(json!("second")));
    assert_eq!(shelf.get(&DraftPlace::Thread).map(|draft| draft.saved_at), Some(at(3)));
    assert!(shelf.get(&DraftPlace::Reply(PostId::new("p2"))).is_none(), "a reply is keyed by its parent");
}

#[test]
fn removing_forgets_only_that_place() {
    let mut shelf = DraftShelf::default();
    shelf.put(DraftPlace::Journal, json!({"body": "dear diary"}), at(1));
    shelf.put(DraftPlace::Quick, json!("a quick thought"), at(2));
    assert!(shelf.remove(&DraftPlace::Journal));
    assert!(!shelf.remove(&DraftPlace::Journal), "already gone");
    assert!(shelf.get(&DraftPlace::Quick).is_some());
}

#[test]
fn the_shelf_drops_the_oldest_past_its_cap() {
    let mut shelf = DraftShelf::default();
    for n in 0..(MAX_SAVED_DRAFTS as i64 + 3) {
        shelf.put(DraftPlace::Edit(PostId::new(format!("p{n}"))), json!(n), at(n));
    }
    assert_eq!(shelf.len(), MAX_SAVED_DRAFTS);
    assert!(shelf.get(&DraftPlace::Edit(PostId::new("p0"))).is_none(), "the oldest went first");
    assert!(shelf.get(&DraftPlace::Edit(PostId::new(format!("p{}", MAX_SAVED_DRAFTS + 2)))).is_some());
}

#[test]
fn json_round_trips_and_bad_entries_are_skipped() {
    let mut shelf = DraftShelf::default();
    shelf.put(DraftPlace::Quote(PostId::new("q")), json!({"texts": ["hi"]}), at(5));
    let raw = shelf.to_json();
    assert_eq!(DraftShelf::from_json(&raw), shelf);
    let damaged = raw.replacen('[', r#"[{"place": "nowhere"},"#, 1);
    assert_eq!(DraftShelf::from_json(&damaged), shelf, "an unreadable entry is dropped, the rest kept");
    assert!(DraftShelf::from_json("not json").is_empty());
}

#[test]
fn a_body_reads_back_as_its_writer_wrote_it() {
    let mut shelf = DraftShelf::default();
    shelf.put(DraftPlace::Quick, json!("words"), at(1));
    let draft = shelf.get(&DraftPlace::Quick).expect("kept");
    assert_eq!(draft.body_as::<String>().as_deref(), Some("words"));
    assert_eq!(draft.body_as::<Vec<u8>>(), None, "another shape is not forced");
}
