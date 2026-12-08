//! What a version is beside an edit of the text: a retraction and taking it back (immutable
//! posts), an agent rethinking its own post, or an older version brought back as a new one.
//! The version shown keeps its mark in its head; a kept version in its record.

use serde::{Deserialize, Serialize};

/// The kind of step a version is, when it is more than an edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VersionMark {
    /// The author retracted the post with this version; its note is the reason.
    Retracted,
    /// The author took the retraction back.
    Unretracted,
    /// An agent revised its own post; its note is the agent's changelog.
    Revised,
    /// An older version brought back as a new one.
    Restored,
}

impl VersionMark {
    pub const ALL: [Self; 4] = [Self::Retracted, Self::Unretracted, Self::Revised, Self::Restored];

    /// Stable key (locale keys `versions.mark.<key>`). Never rename one.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Retracted => "retracted",
            Self::Unretracted => "unretracted",
            Self::Revised => "revised",
            Self::Restored => "restored",
        }
    }
}
