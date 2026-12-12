use super::{newest_first, TrashItem, TrashPayload, KEEP_DAYS};
use crate::domain::{GroundingDocument, NetworkId};
use jiff::{SignedDuration, Timestamp};

const DAY: SignedDuration = SignedDuration::from_hours(24);

fn document(at: Timestamp) -> TrashItem {
    TrashItem::document(GroundingDocument::new("doc_1", NetworkId::new("net"), "Field notes", "Some text"), at)
}

#[test]
fn an_item_is_kept_for_the_keeping_period() {
    let at = Timestamp::from_second(1_700_000_000).expect("a moment");
    let item = document(at);
    assert!(!item.is_expired(at + DAY * (KEEP_DAYS as i32 - 1)));
    assert!(item.is_expired(at + DAY * KEEP_DAYS as i32));
    assert_eq!(item.days_left(at), KEEP_DAYS);
    assert_eq!(item.days_left(at + DAY * 29 + SignedDuration::from_hours(1)), 1, "the last day still counts as one");
    assert_eq!((item.kind_key(), item.title.as_str()), ("document", "Field notes"));
}

#[test]
fn a_post_item_takes_its_first_line_and_the_newest_comes_first() {
    let mut post = crate::state::seed::seed_posts().remove(0);
    post.content = "First line\nsecond line".into();
    let at = Timestamp::from_second(1_700_000_000).expect("a moment");
    let item = TrashItem::post(vec![post.clone()], Vec::new(), at + DAY).expect("an item");
    assert_eq!((item.id.as_str(), item.title.as_str(), item.kind_key()), (post.id.as_str(), "First line", "post"));
    assert!(matches!(item.payload, TrashPayload::Post { ref posts, .. } if posts.len() == 1));
    let ordered = newest_first(vec![document(at), item]);
    assert!(ordered[0].is_post());
    assert!(TrashItem::post(Vec::new(), Vec::new(), at).is_none());
}

#[test]
fn a_long_first_line_is_cut_short_with_an_ellipsis() {
    let mut post = crate::state::seed::seed_posts().remove(0);
    post.content = "Exploring how language constructs ".repeat(8);
    let item = TrashItem::post(vec![post], Vec::new(), Timestamp::UNIX_EPOCH).expect("an item");
    assert!(item.title.ends_with(" constructs Exploring how…"), "cut after a whole word: {}", item.title);
    assert!(item.title.chars().count() <= 121);
    assert_eq!(document(Timestamp::UNIX_EPOCH).title, "Field notes", "a short title stays whole");
}
