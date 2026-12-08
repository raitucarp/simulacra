//! Agents and versions (immutable posts): an agent revising one of its own posts, ending with
//! a `Changelog:` line in its own voice, and an agent writing the one-line changelog note of a
//! version that has none. The original is never touched: the shell keeps it as a version.

use super::DialecticEngine;
use crate::domain::data::history::stream::CHANGELOG_LABEL;
use crate::domain::{AuthoredPost, Profile};

/// What a version job asks of the agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionTask {
    /// Revise its own post, with this focus (`rethink`, `tighten`, `answer`).
    Revise(String),
    /// Write the changelog note of the edit from `before` to the post's text.
    Note { before: String },
}

/// The ask of a revision with `focus`.
fn focus_line(focus: &str) -> &'static str {
    match focus {
        "tighten" => "Say the same thing more tightly and clearly; keep the claim.",
        "answer" => "Take in what the replies to it said, and change what they convinced you of.",
        _ => "Rethink the claim itself: keep what still holds, change what you no longer believe.",
    }
}

impl DialecticEngine {
    /// The user turn of a version job for `agent`.
    pub(super) fn version_user_prompt(post: &AuthoredPost, agent: &Profile, task: &VersionTask) -> String {
        match task {
            VersionTask::Revise(focus) => format!(
                "You wrote this post earlier:\n\"{text}\"\n\nWrite a revised version of it, in your own voice, as {name}. {ask} \
                 The original stays visible as an earlier version, so do not mention editing in the post itself. \
                 End with one last line starting with \"{CHANGELOG_LABEL}\" that says in a few words, in your voice, what changed and why.",
                text = post.post.content,
                name = agent.name,
                ask = focus_line(focus),
            ),
            VersionTask::Note { before } => format!(
                "A post changed from:\n\"{before}\"\nto:\n\"{after}\"\n\nWrite a one-line changelog note (under 15 words) saying what changed. \
                 Reply with the note only.",
                after = post.post.content,
            ),
        }
    }

    /// The offline text of a version job: the post with a closing thought, or a plain note.
    pub(super) fn version_heuristic_text(post: &AuthoredPost, agent: &Profile, task: &VersionTask) -> String {
        match task {
            VersionTask::Revise(_) => {
                let text = format!("{} Though I hold it less tightly now.\n{CHANGELOG_LABEL} Softened the claim after the replies.", post.post.content.trim());
                super::heuristic::styled(agent, text)
            }
            VersionTask::Note { .. } => "Reworded and extended the thought.".to_string(),
        }
    }
}
