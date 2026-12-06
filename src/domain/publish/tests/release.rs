//! Releases: version numbers, records and differences; pins in snapshots and books.

use super::{at, book, id, source, spec};
use crate::domain::data::history::SemVer;
use crate::domain::publish::format::FormatKey;
use crate::domain::publish::release::ReleaseDiff;
use crate::domain::publish::spec::EntryItem;
use crate::domain::publish::target::{git_steps, pages_steps, TargetKind, PAGES_BRANCH};
use crate::domain::PostId;

fn shown(_: &PostId) -> SemVer {
    SemVer::new(1, 1, 0)
}

#[test]
fn a_snapshot_uses_pinned_versions_and_otherwise_the_shown_one() {
    let posts = spec().snapshot(&shown);
    assert_eq!(posts, [(id("p3"), SemVer::new(1, 1, 0)), (id("p1"), SemVer::new(1, 1, 0)), (id("p2"), SemVer::ORIGINAL)]);
}

#[test]
fn a_book_reads_each_post_at_its_pin() {
    let source = source();
    let book = crate::domain::publish::Book::read("pub_1", &spec(), &source, SemVer::ORIGINAL, at("2026-12-01T09:00:00Z"));
    assert!(source.asked.borrow().contains(&(id("p2"), Some(SemVer::ORIGINAL))));
    assert!(source.asked.borrow().contains(&(id("p1"), None)));
    let chapter = book.pieces.iter().find(|p| p.post.as_ref().is_some_and(|(post, _)| post == &id("p2"))).expect("p2");
    assert_eq!(chapter.post.as_ref().map(|(_, v)| *v), Some(SemVer::ORIGINAL));
    assert!(chapter.blocks.iter().all(|b| !matches!(b, crate::domain::publish::Block::Image { .. })), "the first version had no picture");
}

#[test]
fn a_post_that_is_gone_is_left_out() {
    let mut spec = spec();
    spec.add_post(id("missing"));
    let book = crate::domain::publish::Book::read("pub_1", &spec, &source(), SemVer::ORIGINAL, at("2026-12-01T09:00:00Z"));
    assert_eq!(book.pieces.len(), spec.entries.len() - 1);
}

#[test]
fn releases_are_numbered_by_what_changed() {
    let mut spec = spec();
    let now = at("2026-12-01T09:00:00Z");
    let first = spec.snapshot(&shown);
    assert_eq!(spec.next_version(&first), SemVer::ORIGINAL);
    assert_eq!(spec.record_release(first.clone(), now, TargetKind::Folder, FormatKey::Html, "C:/out"), SemVer::ORIGINAL);
    assert_eq!(spec.record_release(first.clone(), now, TargetKind::Folder, FormatKey::Epub, "C:/out"), SemVer::ORIGINAL, "nothing changed");
    let mut edited = first.clone();
    edited[0].1 = SemVer::new(1, 2, 0);
    assert_eq!(spec.record_release(edited.clone(), now, TargetKind::Git, FormatKey::Site, "C:/repo"), SemVer::new(1, 0, 1));
    let mut added = edited.clone();
    added.push((id("p4"), SemVer::ORIGINAL));
    assert_eq!(spec.record_release(added.clone(), now, TargetKind::GitHubPages, FormatKey::Site, "C:/repo"), SemVer::new(1, 1, 0));
    assert_eq!(spec.record_release(added[1..].to_vec(), now, TargetKind::Folder, FormatKey::Pdf, "C:/out"), SemVer::new(2, 0, 0));
    let last = spec.last_release().expect("recorded");
    assert_eq!((last.target, last.format, last.place.as_str()), (TargetKind::Folder, FormatKey::Pdf, "C:/out"));
    assert_eq!(spec.releases.len(), 5);
    let json = serde_json::to_string(&spec).expect("json");
    assert_eq!(serde_json::from_str::<crate::domain::publish::PublicationSpec>(&json).expect("back").releases, spec.releases);
}

#[test]
fn the_difference_names_added_removed_changed_and_reordered_posts() {
    let before = vec![(id("a"), SemVer::ORIGINAL), (id("b"), SemVer::ORIGINAL), (id("c"), SemVer::ORIGINAL)];
    let after = vec![(id("c"), SemVer::new(1, 1, 0)), (id("a"), SemVer::ORIGINAL), (id("d"), SemVer::ORIGINAL)];
    let diff = ReleaseDiff::between(&before, &after);
    assert_eq!(diff.added, [id("d")]);
    assert_eq!(diff.removed, [id("b")]);
    assert_eq!(diff.changed, [(id("c"), SemVer::ORIGINAL, SemVer::new(1, 1, 0))]);
    assert!(diff.reordered);
    let moved = ReleaseDiff::between(&before, &[before[1].clone(), before[0].clone(), before[2].clone()]);
    assert!(moved.reordered && moved.added.is_empty() && moved.removed.is_empty());
    assert_eq!(moved.bump(), crate::domain::data::history::Bump::Minor);
    assert!(ReleaseDiff::between(&before, &before).is_empty());
    assert_eq!(spec().since_last(&before).added.len(), 3, "everything is new before the first release");
}

#[test]
fn online_steps_use_the_users_git() {
    assert!(TargetKind::Git.is_online() && TargetKind::GitHubPages.is_online() && !TargetKind::Folder.is_online());
    let steps = git_steps("book", "Publish 1.0.0");
    assert_eq!(steps[0].0, ["add", "--all", "--", "book"]);
    assert_eq!(steps.last().map(|s| s.0.clone()), Some(vec!["push".to_string()]));
    let pages = pages_steps("https://example.com/r.git", "Publish");
    assert!(pages.iter().any(|s| s.0.contains(&PAGES_BRANCH.to_string())));
    assert_eq!(pages.last().map(|s| s.0[..2].to_vec()), Some(vec!["push".to_string(), "--force".to_string()]));
}

#[test]
fn the_book_keeps_footnotes_numbered_and_pieces_in_order() {
    let book = book();
    assert_eq!(book.footnotes().map(|n| n.number).collect::<Vec<_>>(), [1]);
    assert_eq!(book.contents().map(|(_, p)| p.title.as_str()).collect::<Vec<_>>(), ["Part one", "Beginnings", "Walks"], "a part made of a note heads the contents too");
    assert!(matches!(spec().entries[4].item, EntryItem::Separator));
}
