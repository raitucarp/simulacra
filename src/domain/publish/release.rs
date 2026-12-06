//! Releases: what each publish recorded (version, date, target, format, place and the posts at
//! their versions), so it can be published again or compared with the chain now.

use super::format::FormatKey;
use super::spec::{EntryItem, PublicationSpec};
use super::target::TargetKind;
use crate::domain::data::history::{Bump, SemVer};
use crate::domain::PostId;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// One publish.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub version: SemVer,
    pub at: Timestamp,
    pub target: TargetKind,
    pub format: FormatKey,
    /// Where it went: the folder, file or repository.
    pub place: String,
    /// Each post published, at the version it was published at.
    #[serde(default)]
    pub posts: Vec<(PostId, SemVer)>,
}

/// What changed between two lists of published posts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReleaseDiff {
    pub added: Vec<PostId>,
    pub removed: Vec<PostId>,
    /// Posts in both, at another version.
    pub changed: Vec<(PostId, SemVer, SemVer)>,
    /// Whether the posts kept are in another order.
    pub reordered: bool,
}

impl ReleaseDiff {
    pub fn between(before: &[(PostId, SemVer)], after: &[(PostId, SemVer)]) -> Self {
        let find = |list: &[(PostId, SemVer)], id: &PostId| list.iter().find(|(other, _)| other == id).map(|(_, v)| *v);
        let added = after.iter().filter(|(id, _)| find(before, id).is_none()).map(|(id, _)| id.clone()).collect();
        let removed = before.iter().filter(|(id, _)| find(after, id).is_none()).map(|(id, _)| id.clone()).collect();
        let changed = after.iter().filter_map(|(id, now)| find(before, id).filter(|was| was != now).map(|was| (id.clone(), was, *now))).collect();
        let kept = |list: &[(PostId, SemVer)], other: &[(PostId, SemVer)]| list.iter().filter(|(id, _)| find(other, id).is_some()).map(|(id, _)| id.clone()).collect::<Vec<_>>();
        let reordered = kept(before, after) != kept(after, before);
        Self { added, removed, changed, reordered }
    }

    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.changed.is_empty() && !self.reordered
    }

    /// The bump a release with this difference takes: posts taken out make a major version,
    /// posts added or moved a minor one, posts edited a patch.
    pub fn bump(&self) -> Bump {
        if !self.removed.is_empty() {
            Bump::Major
        } else if !self.added.is_empty() || self.reordered {
            Bump::Minor
        } else {
            Bump::Patch
        }
    }
}

impl PublicationSpec {
    /// Each post of the chain at the version it would be published at (`shown`: the version a
    /// post shows now).
    pub fn snapshot(&self, shown: &dyn Fn(&PostId) -> SemVer) -> Vec<(PostId, SemVer)> {
        let mut posts: Vec<(PostId, SemVer)> = Vec::new();
        for entry in &self.entries {
            if let EntryItem::Post { id, version } = &entry.item {
                if !posts.iter().any(|(seen, _)| seen == id) {
                    posts.push((id.clone(), version.unwrap_or_else(|| shown(id))));
                }
            }
        }
        posts
    }

    /// The version the next release takes: `1.0.0` first, then bumped by what changed since
    /// the last (a publish with nothing changed keeps the number).
    pub fn next_version(&self, posts: &[(PostId, SemVer)]) -> SemVer {
        match self.last_release() {
            None => SemVer::ORIGINAL,
            Some(last) => {
                let diff = ReleaseDiff::between(&last.posts, posts);
                if diff.is_empty() { last.version } else { last.version.bumped(diff.bump()) }
            }
        }
    }

    /// What changed since the last release (everything is added before the first).
    pub fn since_last(&self, posts: &[(PostId, SemVer)]) -> ReleaseDiff {
        ReleaseDiff::between(self.last_release().map_or(&[][..], |r| &r.posts), posts)
    }

    /// Records a publish of `posts` as format `format` to `place`, numbered by
    /// [`Self::next_version`]; returns the version.
    pub fn record_release(&mut self, posts: Vec<(PostId, SemVer)>, at: Timestamp, target: TargetKind, format: FormatKey, place: &str) -> SemVer {
        let version = self.next_version(&posts);
        self.releases.push(Release { version, at, target, format, place: place.to_string(), posts });
        version
    }
}
