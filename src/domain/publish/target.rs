//! Where a publication goes. Online targets use the user's own git and its credentials:
//! nothing here holds a token.

use crate::domain::document::keyed::keyed_enum;
use serde::{Deserialize, Serialize};

keyed_enum! {
    /// The kind of place. Stored in releases by key: never rename one.
    TargetKind {
        /// Files written to a folder (or one file saved).
        Folder => "folder",
        /// Written into a folder of a git repository, committed and pushed.
        Git => "git",
        /// A static site pushed to the `gh-pages` branch of a repository's `origin`.
        GitHubPages => "github_pages",
    }
}

/// The branch GitHub Pages serves.
pub const PAGES_BRANCH: &str = "gh-pages";

/// A place to publish to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishTarget {
    pub kind: TargetKind,
    /// The folder, or the repository's working folder.
    pub path: String,
    /// The folder inside the repository the files go to (git only; empty: its root).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub subfolder: String,
}

impl TargetKind {
    /// Whether publishing there reaches the network (and so waits for a confirm).
    pub const fn is_online(self) -> bool {
        !matches!(self, Self::Folder)
    }
}

/// One git command, as arguments after `git`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitStep(pub Vec<String>);

fn step(args: &[&str]) -> GitStep {
    GitStep(args.iter().map(|arg| (*arg).to_string()).collect())
}

/// The commands that commit what was written into `subfolder` of the repository and push it.
pub fn git_steps(subfolder: &str, message: &str) -> Vec<GitStep> {
    let what = if subfolder.is_empty() { "." } else { subfolder };
    vec![step(&["add", "--all", "--", what]), step(&["commit", "--quiet", "-m", message]), step(&["push"])]
}

/// The commands that turn a staging folder holding the site into a one-commit `gh-pages`
/// branch and force-push it to `remote` (the repository's `origin` URL).
pub fn pages_steps(remote: &str, message: &str) -> Vec<GitStep> {
    vec![
        step(&["init", "--quiet"]),
        step(&["checkout", "--quiet", "-B", PAGES_BRANCH]),
        step(&["add", "--all"]),
        step(&["commit", "--quiet", "--allow-empty", "-m", message]),
        step(&["push", "--force", remote, &format!("{PAGES_BRANCH}:{PAGES_BRANCH}")]),
    ]
}
