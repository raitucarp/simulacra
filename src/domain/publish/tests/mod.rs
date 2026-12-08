//! Publications: the chain, pins, releases and every writer, against a small book read
//! from a fake source.

mod chain;
mod golden;
mod inline;
mod release;
mod structure;

use super::book::{Book, BookSource, SourcePost};
use super::spec::{ChainEntry, EntryItem, EntryRole, PubMeta, PublicationSpec};
use super::template::TemplateKey;
use crate::domain::data::history::SemVer;
use crate::domain::PostId;
use jiff::Timestamp;
use std::cell::RefCell;

pub(super) fn id(raw: &str) -> PostId {
    PostId::new(raw)
}

pub(super) fn at(raw: &str) -> Timestamp {
    raw.parse().expect("a timestamp")
}

/// Posts by id, each at its kept versions (the last is the one shown); remembers what was
/// asked for.
#[derive(Default)]
pub(super) struct FakeSource {
    pub posts: Vec<(PostId, Vec<SourcePost>)>,
    pub asked: RefCell<Vec<(PostId, Option<SemVer>)>>,
}

impl BookSource for FakeSource {
    fn post(&self, id: &PostId, version: Option<SemVer>) -> Option<SourcePost> {
        self.asked.borrow_mut().push((id.clone(), version));
        let (_, versions) = self.posts.iter().find(|(other, _)| other == id)?;
        match version {
            Some(wanted) => versions.iter().find(|post| post.version == wanted).cloned(),
            None => versions.last().cloned(),
        }
    }
}

fn post(text: &str, author: &str, day: &str, version: SemVer) -> SourcePost {
    SourcePost { text: text.to_string(), author: author.to_string(), at: Some(at(day)), version, ..SourcePost::default() }
}

/// Three posts: an opening with a quote and a margin reply, a chapter with a picture and a
/// link kept at two versions, and an epigraph.
pub(super) fn source() -> FakeSource {
    let opening = SourcePost {
        quoted: Some(("Every word is a door.".into(), "Mara".into())),
        margin: vec![("small rooms".into(), "Like the **attic**.".into(), "Jun".into())],
        ..post("Beginnings\n\nWe write in *small rooms* & <quiet> places.\n\n> A quote kept\n> on two lines", "Ada", "2026-11-01T08:00:00Z", SemVer::ORIGINAL)
    };
    let first = post("Walks\n\nThe first draft.", "Ada", "2026-11-02T08:00:00Z", SemVer::ORIGINAL);
    let second = SourcePost {
        images: vec![("C:/pics/path.png".into(), "A path in the woods".into())],
        link: Some("https://example.com/walks".into()),
        ..post("Walks\n\nWe walked:\n\n- slowly\n- far\n\n```rust\nlet x = 1;\n```", "Ada", "2026-11-03T08:00:00Z", SemVer::new(1, 1, 0))
    };
    let epigraph = post("What is kept is ||loved||.", "Old saying", "2026-10-01T08:00:00Z", SemVer::ORIGINAL);
    FakeSource { posts: vec![(id("p1"), vec![opening]), (id("p2"), vec![first, second]), (id("p3"), vec![epigraph])], ..FakeSource::default() }
}

/// The chain: an epigraph, a part holding two chapters (the second pinned to its first
/// version), a separator and an interlude.
pub(super) fn spec() -> PublicationSpec {
    let mut spec = PublicationSpec::titled("Small Rooms", "en");
    spec.meta = PubMeta { subtitle: "Notes on writing".into(), author: "Ada".into(), licence: "CC BY 4.0".into(), ..spec.meta };
    spec.template = TemplateKey::Book;
    spec.entries = vec![
        ChainEntry { item: EntryItem::Post { id: id("p3"), version: None }, role: EntryRole::Epigraph, depth: 0 },
        ChainEntry { item: EntryItem::Note { text: "Part one".into() }, role: EntryRole::Part, depth: 0 },
        ChainEntry { item: EntryItem::Post { id: id("p1"), version: None }, role: EntryRole::Chapter, depth: 1 },
        ChainEntry { item: EntryItem::Post { id: id("p2"), version: Some(SemVer::ORIGINAL) }, role: EntryRole::Chapter, depth: 1 },
        ChainEntry { item: EntryItem::Separator, role: EntryRole::Interlude, depth: 0 },
        ChainEntry { item: EntryItem::Note { text: "A pause, then *more*.".into() }, role: EntryRole::Interlude, depth: 0 },
    ];
    spec
}

/// The book every writer test writes.
pub(super) fn book() -> Book {
    Book::read("pub_1", &spec(), &source(), SemVer::new(1, 2, 0), at("2026-12-01T09:00:00Z"))
}

/// The same book reading the chapter at the version it shows (with its picture and link).
pub(super) fn book_unpinned() -> Book {
    let mut spec = spec();
    spec.pin(3, None);
    Book::read("pub_1", &spec, &source(), SemVer::new(1, 2, 0), at("2026-12-01T09:00:00Z"))
}
