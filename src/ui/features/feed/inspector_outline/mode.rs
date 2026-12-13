//! How the inspector shows a thread (a view from the registry, epic W), what the outline needs
//! to render, and the commands the inspector sends to the shell.

use super::memory::{OutlineCommand, OutlineMemory};
use crate::domain::views::calendar::YearMonth;
use crate::domain::views::PostView;
use crate::domain::PostId;
use gpui_kit::{App, FocusHandle, Window};
use std::rc::Rc;

/// The inspector's view state as the feed renders it.
#[derive(Clone)]
pub struct InspectorView {
    pub mode: PostView,
    pub outlines: OutlineMemory,
    /// Keyboard focus of the outline.
    pub focus: FocusHandle,
    /// sb E1: the Argument view (set by the shell).
    pub argument: Option<gpui_kit::Entity<crate::ui::features::thinking::argument::ArgumentPanel>>,
    /// W4: the calendar month chosen in the thread rooted at this post (this session).
    pub month: Option<(PostId, YearMonth)>,
    /// P19: the extra pages of replies shown in the thread of this post ("Show N more replies").
    pub more_replies: Option<(PostId, usize)>,
    /// P19: whether the Properties part is open, as the user last left it (unset: open when the post has some).
    pub properties_open: Option<bool>,
    /// P17: the conversation's scroll, put where each thread was left by the shell.
    pub scroll: gpui_kit::ScrollHandle,
    /// P18: whether agents can speak and why not (the title bar chip's status), for the "No
    /// replies yet" card and the first steps of an empty network (`None`: not known).
    pub agents: Option<crate::agent::schedule::AgentsStatus>,
}

impl InspectorView {
    /// The extra pages of replies shown under `focused`.
    pub fn more_pages(&self, focused: &PostId) -> usize {
        self.more_replies.as_ref().filter(|(id, _)| id == focused).map_or(0, |(_, pages)| *pages)
    }
}

/// Something done in the inspector's chrome or outline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InspectorCommand {
    SetMode(PostView),
    /// `command` in the outline of the thread rooted at `root`.
    Outline { root: PostId, command: OutlineCommand },
    /// W4: show `month` in the calendar of the thread rooted at `root`.
    Month { root: PostId, month: YearMonth },
    /// "Turn on autonomous posting" on the "No replies yet" card.
    EnableAutonomy,
    /// P19: one more page of replies in the thread of this post.
    MoreReplies(PostId),
    /// P19: opens or folds the Properties part (remembered).
    ShowProperties(bool),
    /// P18: "Ask an agent to reply" to the post nobody has answered.
    AskReply(PostId),
    /// P18: "Connect a model" (Settings › AI & Models).
    OpenAiSettings,
    /// P18: "Change quiet hours" (Settings › Agents).
    OpenAgentSettings,
}

/// Sends an inspector command to the shell.
pub type InspectorCallback = Rc<dyn Fn(InspectorCommand, &mut Window, &mut App) + 'static>;
