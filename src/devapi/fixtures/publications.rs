//! The `publications` set: the demo with a short book on attention, for the pictures of the
//! Publications and Versions guides. It is made six days ago with two parts of posts (one pinned
//! to its first version), gets a separator and an interlude the day after, is published once as
//! a PDF three days ago, and takes one more post two hours ago: so it has a release, changes since
//! it, and three versions in the Versions place.

use crate::domain::data::history::SemVer;
use crate::domain::publish::{ChainEntry, EntryItem, EntryRole, FormatKey, PubMeta, PublicationSpec, TargetKind, TemplateKey};
use crate::domain::PostId;
use crate::error::Result;
use crate::state::AppState;
use jiff::{Timestamp, ToSpan};

/// The book's title: words of the demo post it opens with, so a shot can click its card.
pub const TITLE: &str = "Reading slowly";
const SUBTITLE: &str = "Notes on attention";
/// The first part (post, role, depth); its opening post is pinned to its first version.
const FIRST: [(&str, EntryRole, u8); 4] = [("demo_p35", EntryRole::Epigraph, 0), ("demo_p03", EntryRole::Part, 0), ("demo_p04", EntryRole::Chapter, 1), ("demo_p23", EntryRole::Chapter, 1)];
const PINNED: &str = "demo_p03";
/// The second part, added after the separator and the interlude.
const SECOND: [(&str, EntryRole, u8); 2] = [("demo_p30", EntryRole::Part, 0), ("demo_p31", EntryRole::Chapter, 1)];
const INTERLUDE: &str = "Between attending and knowing, a short walk.";
/// Where the release went, and the post added since.
const PLACE: &str = "Documents/reading-slowly.pdf";
const ADDED: &str = "demo_p28";

pub(super) fn add(state: &mut AppState, now: Timestamp) -> Result<()> {
    let author = state.current_profile().map(|profile| profile.name.clone()).unwrap_or_default();
    let id = crate::time::with_now(now - (6 * 24).hours(), || state.create_publication(first_part(&author)))?;
    crate::time::with_now(now - (5 * 24).hours(), || state.edit_publication(&id, second_part))?;
    state.record_release(&id, TargetKind::Folder, FormatKey::Pdf, PLACE, now - (3 * 24).hours())?;
    crate::time::with_now(now - 2.hours(), || state.add_to_publication(&id, vec![PostId::new(ADDED)])).map(drop)
}

fn entry((post, role, depth): (&str, EntryRole, u8)) -> ChainEntry {
    let version = (post == PINNED).then_some(SemVer::ORIGINAL);
    ChainEntry { item: EntryItem::Post { id: PostId::new(post), version }, role, depth }
}

/// The book as it was made: its details, the Book template and the first part.
fn first_part(author: &str) -> PublicationSpec {
    let meta = PubMeta { title: TITLE.into(), subtitle: SUBTITLE.into(), author: author.into(), language: "en".into(), ..PubMeta::default() };
    PublicationSpec { entries: FIRST.map(entry).to_vec(), meta, template: TemplateKey::Book, releases: Vec::new() }
}

/// A separator, an interlude, then the second part.
fn second_part(spec: &mut PublicationSpec) {
    spec.add_separator(None);
    spec.add_interlude(None, INTERLUDE);
    spec.entries.extend(SECOND.map(entry));
}
