//! What the sheet shows: the list, or one pane with the choices made in it so far.

use crate::domain::{NetworkId, PostId, ProfileId};
use crate::state::{MoveChoice, ThreadChoice};
use std::collections::BTreeSet;

/// The choices of the move pane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveDraft {
    pub from: NetworkId,
    pub to: Option<NetworkId>,
    /// Every post, or only the ticked threads.
    pub all_posts: bool,
    pub posts: BTreeSet<PostId>,
    pub profiles: BTreeSet<ProfileId>,
    pub documents: BTreeSet<String>,
    /// The threads that can be moved, read when the pane opened.
    pub threads: Vec<ThreadChoice>,
}

impl MoveDraft {
    /// Nothing chosen yet, every thread of `from` offered.
    pub fn new(from: NetworkId, threads: Vec<ThreadChoice>) -> Self {
        Self { from, to: None, all_posts: false, posts: BTreeSet::new(), profiles: BTreeSet::new(), documents: BTreeSet::new(), threads }
    }

    /// Whether anything would move.
    pub fn is_empty(&self) -> bool {
        !self.all_posts && self.posts.is_empty() && self.profiles.is_empty() && self.documents.is_empty()
    }

    /// The posts that go with the ticked threads (each with its replies).
    pub fn chosen_posts(&self) -> usize {
        match self.all_posts {
            true => self.threads.iter().map(|thread| thread.replies + 1).sum(),
            false => self.threads.iter().filter(|thread| self.posts.contains(&thread.id)).map(|thread| thread.replies + 1).sum(),
        }
    }

    /// The choice as the store takes it.
    pub fn choice(&self) -> MoveChoice {
        MoveChoice { all_posts: self.all_posts, posts: self.posts.iter().cloned().collect(), agents: self.profiles.iter().cloned().collect(), documents: self.documents.iter().cloned().collect() }
    }
}

/// The choices of the delete pane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteDraft {
    pub id: NetworkId,
    /// Move its content to `target` first (else it goes to the Trash with the network).
    pub keep_content: bool,
    pub target: Option<NetworkId>,
}

/// The list or one pane.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum NetworksPane {
    #[default]
    List,
    Edit(NetworkId),
    Move(MoveDraft),
    Merge { from: NetworkId, into: Option<NetworkId> },
    Delete(DeleteDraft),
}

impl NetworksPane {
    /// The network the pane is about.
    pub fn network(&self) -> Option<&NetworkId> {
        match self {
            Self::List => None,
            Self::Edit(id) | Self::Merge { from: id, .. } | Self::Delete(DeleteDraft { id, .. }) => Some(id),
            Self::Move(draft) => Some(&draft.from),
        }
    }

    /// Picks `target` as where content goes.
    pub fn pick_target(&mut self, target: NetworkId) {
        match self {
            Self::Move(draft) => draft.to = Some(target),
            Self::Merge { into, .. } => *into = Some(target),
            Self::Delete(draft) => draft.target = Some(target),
            Self::List | Self::Edit(_) => {}
        }
    }

    /// Where content goes, once picked.
    pub fn target(&self) -> Option<&NetworkId> {
        match self {
            Self::Move(draft) => draft.to.as_ref(),
            Self::Merge { into, .. } => into.as_ref(),
            Self::Delete(draft) => draft.target.as_ref(),
            Self::List | Self::Edit(_) => None,
        }
    }
}
