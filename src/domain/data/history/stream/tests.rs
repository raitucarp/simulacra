//! The version stream: events from a post's versions, the filters, day groups, changelog
//! notes, and the bump edge cases the stream labels.

use super::*;
use crate::domain::data::history::{version_list, Revision, RevisionSubject, VersionHead};
use jiff::tz::TimeZone;

fn at(day: i8, hour: i8) -> Timestamp {
    crate::time::utc(2026, 11, day, hour, 0, 0)
}

fn author(id: &str, agent: bool) -> VersionAuthor {
    VersionAuthor { id: ProfileId::new(id), agent }
}

/// A post at 1.0.0 → 1.1.0 (kept) → 2.0.0 (shown), and a branch 1.0.1 from the original.
fn versions() -> Vec<Version> {
    let post = PostId::new("p1");
    let subject = RevisionSubject::Post(post);
    let original = Revision { version: Some(SemVer::ORIGINAL), edited_at: Some(at(1, 9)), ..Revision::of(subject.clone(), "The mind is a mirror.", at(2, 9)) };
    let minor = Revision { parent_id: Some(original.id.clone()), version: Some(SemVer::new(1, 1, 0)), bump: Bump::Minor, note: "added a line".into(), edited_at: Some(at(2, 9)), ..Revision::of(subject.clone(), "The mind is a mirror. It shows what we bring.", at(3, 9)) };
    let branch = Revision { parent_id: Some(original.id.clone()), version: Some(SemVer::new(1, 0, 1)), bump: Bump::Patch, edited_at: Some(at(2, 20)), ..Revision::of(subject, "The mind is a mirror!", at(2, 21)) };
    let head = VersionHead { id: RevisionId::new("head"), version: SemVer::new(2, 0, 0), parent: Some(minor.id.clone()), bump: Some(Bump::Major), note: "retracted: wrong".into(), edited_at: Some(at(3, 9)), mark: Some(VersionMark::Retracted) };
    version_list("", "Attention is generosity.", Some(&head), &[original, minor, branch])
}

#[test]
fn every_edited_version_is_one_event_newest_first() {
    let events = events_of(&PostId::new("p1"), &author("u", false), "The mind", &versions());
    let steps: Vec<(Option<SemVer>, SemVer)> = events.iter().map(|e| (e.from, e.to)).collect();
    assert_eq!(steps, vec![(Some(SemVer::new(1, 1, 0)), SemVer::new(2, 0, 0)), (Some(SemVer::ORIGINAL), SemVer::new(1, 0, 1)), (Some(SemVer::ORIGINAL), SemVer::new(1, 1, 0))]);
    assert!(events[0].current && !events[1].current);
    assert_eq!((events[0].mark, events[0].bump, events[0].note.as_str()), (Some(VersionMark::Retracted), Bump::Major, "retracted: wrong"));
    assert_eq!(events[2].before, "The mind is a mirror.");
    assert!(events[1].first && events[2].first && !events[0].first, "only edits of the original are first revisions");
    assert!(events[2].diff().iter().any(|op| matches!(op, DiffOp::Added(_))));
}

#[test]
fn a_post_never_edited_has_no_events() {
    let list = version_list("", "Untouched.", None, &[]);
    assert!(events_of(&PostId::new("p"), &author("u", false), "Untouched", &list).is_empty());
}

fn event(who: &VersionAuthor, bump: Bump, when: Timestamp) -> VersionEvent {
    VersionEvent { post: PostId::new("p"), kind: crate::domain::post::KindKey::Standard, author: who.clone(), title: String::new(), version: None, parent: None, from: Some(SemVer::ORIGINAL), to: SemVer::ORIGINAL.bumped(bump), bump, note: String::new(), at: when, before: String::new(), after: String::new(), mark: None, current: false, first: false }
}

#[test]
fn filters_narrow_by_author_bump_and_window() {
    let (me, ada, bo) = (author("me", false), author("ada", true), author("bo", true));
    let now = at(20, 12);
    let events = vec![event(&me, Bump::Patch, at(20, 8)), event(&ada, Bump::Major, at(18, 8)), event(&bo, Bump::Minor, at(1, 8))];
    let utc = TimeZone::UTC;
    let count = |filter: StreamFilter| filter.apply(&events, now, &utc).len();
    assert_eq!(count(StreamFilter::default()), 3);
    assert_eq!(count(StreamFilter { who: WhoFilter::Mine, ..StreamFilter::default() }), 1);
    assert_eq!(count(StreamFilter { who: WhoFilter::Agents, ..StreamFilter::default() }), 2);
    assert_eq!(count(StreamFilter { who: WhoFilter::Agent(ProfileId::new("bo")), ..StreamFilter::default() }), 1);
    assert_eq!(count(StreamFilter { bump: Some(Bump::Major), ..StreamFilter::default() }), 1);
    assert_eq!(count(StreamFilter { window: DateWindow::Today, ..StreamFilter::default() }), 1);
    assert_eq!(count(StreamFilter { window: DateWindow::Week, ..StreamFilter::default() }), 2);
    assert_eq!(count(StreamFilter { window: DateWindow::Month, ..StreamFilter::default() }), 3);
    assert_eq!(count(StreamFilter { who: WhoFilter::Agents, bump: Some(Bump::Minor), window: DateWindow::Week }), 0);
}

#[test]
fn events_group_by_local_day_newest_first() {
    let me = author("me", false);
    let mut events = vec![event(&me, Bump::Patch, at(3, 23)), event(&me, Bump::Minor, at(3, 1)), event(&me, Bump::Major, at(2, 12))];
    sort_newest_first(&mut events);
    let utc: Vec<usize> = day_groups(events.clone(), &TimeZone::UTC).iter().map(|g| g.events.len()).collect();
    assert_eq!(utc, vec![2, 1]);
    let east = TimeZone::fixed(jiff::tz::offset(3));
    let shifted: Vec<usize> = day_groups(events, &east).iter().map(|g| g.events.len()).collect();
    assert_eq!(shifted, vec![1, 1, 1], "23:00 UTC is the next day three hours east");
}

#[test]
fn an_agents_revision_ends_with_its_changelog_line() {
    let (body, note) = split_changelog("Attention is waiting.\nNot effort.\n\nChangelog: I had confused effort with care.");
    assert_eq!((body.as_str(), note.as_str()), ("Attention is waiting.\nNot effort.", "I had confused effort with care."));
    let (body, note) = split_changelog("- **changelog:** tightened it\nOne line.");
    assert_eq!((body.as_str(), note.as_str()), ("One line.", "tightened it"));
    let (body, note) = split_changelog("No note here.");
    assert_eq!((body.as_str(), note.as_str()), ("No note here.", ""));
}

#[test]
fn notes_are_one_short_line() {
    assert_eq!(clean_note("  \n \"Fixed a typo\"\nand more"), "Fixed a typo");
    let long = "word ".repeat(60);
    let cut = clean_note(&long);
    assert!(cut.chars().count() <= NOTE_MAX_CHARS && cut.ends_with('\u{2026}'), "{cut}");
    assert_eq!(clean_note(""), "");
}

#[test]
fn bump_suggestions_at_the_edges() {
    let cases = [
        ("same text", "Habits compound.", "Habits compound.", Bump::Patch),
        ("a retraction keeps the text", "", "", Bump::Patch),
        ("case only", "habits compound", "HABITS COMPOUND", Bump::Patch),
        ("first words", "", "Something new.", Bump::Minor),
        ("everything removed", "Habits compound.", "", Bump::Major),
        ("one word, replaced", "Yes", "No", Bump::Major),
        ("unicode words", "Le cœur a ses raisons.", "Le cœur a ses raisons que la raison ignore.", Bump::Minor),
    ];
    for (why, old, new, expected) in cases {
        assert_eq!(Bump::between(old, new), expected, "{why}");
    }
}
