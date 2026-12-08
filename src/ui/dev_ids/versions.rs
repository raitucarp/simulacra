//! The Versions place (immutable posts); see the parent module for the rules.

/// The place, and `versions-tab:<tab>`.
pub const VERSIONS: &str = "versions-root";
pub const VERSIONS_TAB: &str = "versions-tab";
/// The filter chips: `versions-who:<key>`, `versions-bump:<key>`, `versions-window:<key>`.
pub const VERSIONS_WHO: &str = "versions-who";
pub const VERSIONS_BUMP: &str = "versions-bump";
pub const VERSIONS_WINDOW: &str = "versions-window";
/// `version-entry:<version>` in the stream, and its diff toggle `version-diff:<version>`.
pub const VERSION_ENTRY: &str = "version-entry";
pub const VERSION_DIFF: &str = "version-diff";
/// The timeline: its diff mode switch, restore and draft-note buttons.
pub const VERSIONS_DIFF_MODE: &str = "versions-diff-mode";
pub const VERSIONS_RESTORE: &str = "versions-restore";
pub const VERSIONS_DRAFT_NOTE: &str = "versions-draft-note";
/// The semver badge on a post card: `post-version-badge:<post>`.
pub const POST_VERSION_BADGE: &str = "post-version-badge";
