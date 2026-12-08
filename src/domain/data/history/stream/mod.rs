//! The version stream: every edit of every versioned post as one event, from the version it
//! was edited from to the version it made, with its bump, changelog note and both texts (for
//! the word diff). Any post whose edits are kept as versions joins the stream through
//! [`events_of`]: user and agent posts, rules, frames and every other post kind alike.

mod changelog; // agents' revisions and drafted notes
mod filter;

pub use changelog::{clean_note, split_changelog, CHANGELOG_LABEL, NOTE_MAX_CHARS};
pub use filter::{day_groups, DateWindow, DayGroup, StreamFilter, WhoFilter};

use super::{word_diff, Bump, DiffOp, RevisionId, SemVer, Version, VersionKind, VersionMark};
use crate::domain::post::KindKey;
use crate::domain::{PostId, ProfileId};
use jiff::Timestamp;

/// Who wrote a versioned post, as the stream filters it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionAuthor {
    pub id: ProfileId,
    /// An agent (else one of the user's personas).
    pub agent: bool,
}

/// One version made by an edit.
#[derive(Debug, Clone, PartialEq)]
pub struct VersionEvent {
    pub post: PostId,
    /// What the post is (a rule, a publication and a frame board show it).
    pub kind: KindKey,
    pub author: VersionAuthor,
    /// The post's opening words as it reads now.
    pub title: String,
    /// The version's id in the post's tree.
    pub version: Option<RevisionId>,
    /// The version it was edited from, and its number (`None` when that one had none).
    pub parent: Option<RevisionId>,
    pub from: Option<SemVer>,
    pub to: SemVer,
    pub bump: Bump,
    pub note: String,
    pub at: Timestamp,
    /// The text it was edited from, and its own.
    pub before: String,
    pub after: String,
    pub mark: Option<VersionMark>,
    /// It is the version the post shows.
    pub current: bool,
    /// It is the post's first revision (edited from the original).
    pub first: bool,
}

impl VersionEvent {
    /// The word diff from the version it was edited from.
    pub fn diff(&self) -> Vec<DiffOp> {
        word_diff(&self.before, &self.after)
    }
}

/// The events of one post's `versions` (as [`super::version_list`] gives them), newest first:
/// one per numbered version edited from another listed version.
pub fn events_of(post: &PostId, author: &VersionAuthor, title: &str, versions: &[Version]) -> Vec<VersionEvent> {
    let parent_of = |version: &Version| version.parent.as_ref().and_then(|parent| versions.iter().find(|v| v.id.as_ref() == Some(parent)));
    let event = |version: &Version| {
        let (parent, to, at) = (parent_of(version)?, version.number?, version.edited_at.or(version.replaced_at)?);
        Some(VersionEvent {
            post: post.clone(),
            kind: KindKey::Standard,
            author: author.clone(),
            title: title.to_string(),
            version: version.id.clone(),
            parent: parent.id.clone(),
            from: parent.number,
            to,
            bump: version.bump.unwrap_or_else(|| parent.number.map_or(Bump::Minor, |from| super::step_bump(from, to))),
            note: version.note.clone(),
            at,
            before: parent.content.clone(),
            after: version.content.clone(),
            mark: version.mark,
            current: version.kind == VersionKind::Current,
            first: parent.kind == VersionKind::Original || parent.parent.is_none(),
        })
    };
    let mut events: Vec<VersionEvent> = versions.iter().filter_map(event).collect();
    sort_newest_first(&mut events);
    events
}

/// Newest first; ties put the higher number first.
pub fn sort_newest_first(events: &mut [VersionEvent]) {
    events.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| b.to.cmp(&a.to)).then_with(|| a.post.as_str().cmp(b.post.as_str())));
}

#[cfg(test)]
mod tests;
