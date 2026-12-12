//! What AI had a hand in a post (U-15, U-17): the run that wrote an agent's post (what started
//! it, on which provider and model), or the AI-written text in a post of the user's (an Alchemy
//! output, an Arena verdict or summary, a Text studio rewrite). Kept in the post's extras;
//! field names and keys are persisted, never rename one. Posts written before it read as none.

use crate::domain::ProfileId;
use serde::{Deserialize, Serialize};

/// The provider and model a text came from, as they were called when it was written.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ModelRef {
    pub provider: String,
    pub model: String,
}

impl ModelRef {
    pub fn new(provider: impl Into<String>, model: impl Into<String>) -> Self {
        Self { provider: provider.into(), model: model.into() }
    }

    /// "Gemini · gemini-2.5-flash", or whichever half is known.
    pub fn label(&self) -> String {
        let parts: Vec<&str> = [self.provider.trim(), self.model.trim()].into_iter().filter(|part| !part.is_empty()).collect();
        parts.join(" · ")
    }
}

/// What the AI was asked to do.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AiAsk {
    /// Reply to the post it answers.
    #[default]
    Reply,
    /// Start a new post, from a topic and/or a vault document (by id).
    NewPost {
        #[serde(default, skip_serializing_if = "String::is_empty")]
        topic: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        document: Option<String>,
    },
    /// Report progress on one to-do of the post it answers.
    Progress { item: String },
    /// Reply through a lens (the post keeps its lens).
    Lens,
    /// Fill a place of a frame.
    Frame,
    /// Answer an AI node of an Alchemy graph that wrote the post.
    Alchemy,
    /// Judge a debate (the verdict post of a published debate).
    Verdict,
    /// Compile an experiment's answers (its summary post).
    Summary,
    /// Rewrite the text in the Text studio.
    Studio,
    /// Introduce itself to the network (a new agent's first post, P13).
    Introduce,
}

impl AiAsk {
    /// Stable key (locale keys `provenance.asked.<key>`).
    pub const fn key(&self) -> &'static str {
        match self {
            Self::Reply => "reply",
            Self::NewPost { .. } => "new_post",
            Self::Progress { .. } => "progress",
            Self::Lens => "lens",
            Self::Frame => "frame",
            Self::Alchemy => "alchemy",
            Self::Verdict => "verdict",
            Self::Summary => "summary",
            Self::Studio => "studio",
            Self::Introduce => "introduce",
        }
    }

    /// Whether the same agent can be asked again for the same thing on the same post.
    pub const fn can_ask_again(&self) -> bool {
        matches!(self, Self::Reply | Self::NewPost { .. } | Self::Progress { .. } | Self::Lens)
    }
}

/// How AI made (some of) a post.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MadeWithAi {
    pub asked: AiAsk,
    /// The agent who wrote the text, when it is not the post's author (or `None`: not known).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<ProfileId>,
    /// The provider and model (`None`: not known, as for an Alchemy answer cached earlier).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelRef>,
}

impl MadeWithAi {
    /// A record of `asked`, nothing else known.
    pub fn of(asked: AiAsk) -> Self {
        Self { asked, ..Self::default() }
    }

    pub fn by(mut self, agent: Option<ProfileId>) -> Self {
        self.agent = agent;
        self
    }

    pub fn on(mut self, model: Option<ModelRef>) -> Self {
        self.model = model.filter(|model| !model.label().is_empty());
        self
    }
}

/// What asking an agent's `post` again repeats (U-17): its record's ask, or, for a post written
/// before records were kept, a reply to its parent (through its lens, if it has one) or a new
/// post. `None` for a frame's piece and an Alchemy answer, which their own screens ask again.
pub fn repeat_ask(post: &super::Post) -> Option<AiAsk> {
    if post.extras.slot.is_some() || post.extras.alchemy.is_some() {
        return None;
    }
    match post.extras.made.as_deref() {
        Some(made) => made.asked.can_ask_again().then(|| made.asked.clone()),
        None if post.extras.lens.is_some() => Some(AiAsk::Lens),
        None if post.reply_to_id.is_some() => Some(AiAsk::Reply),
        None => Some(AiAsk::NewPost { topic: String::new(), document: None }),
    }
}
