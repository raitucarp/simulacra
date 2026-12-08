//! The pictures of the Versions place (immutable posts): the retraction mark, the spot of a
//! post's first revision, and a badge per bump level. Its empty state and guide card are
//! `EmptyKey::NoVersions` and `GuideKey::Versions`.

use super::keys::{IllustrationKind, ILLUSTRATION_EXT, ILLUSTRATION_ROOT};
use crate::domain::data::history::Bump;

art_keys! {
    /// A picture of the Versions place, one per file of `illustrations/versions/`.
    VersionArt in "versions" as TraitCard {
        Retracted => "retracted", FirstRevision => "first_revision",
        BumpMajor => "bump_major", BumpMinor => "bump_minor", BumpPatch => "bump_patch",
    }
}

impl VersionArt {
    /// The badge of a bump level.
    pub const fn bump(bump: Bump) -> Self {
        match bump {
            Bump::Major => Self::BumpMajor,
            Bump::Minor => Self::BumpMinor,
            Bump::Patch => Self::BumpPatch,
        }
    }
}
