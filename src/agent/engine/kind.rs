//! What an engine job generates: a reply to a post, a new top-level post from a seed, a
//! progress reply on a to-do the post's author delegated to the agent (D12), or a reply through a lens (N16).

use super::reply::{build_reply, build_root_post};
use super::DialecticEngine;
use crate::domain::alchemy::{AiRequest, AlchemyMark};
use crate::domain::frames::{agent_line, split_reply, FillContext, Place, Slot, ToolKey};
use crate::domain::post::lens::Lens;
use crate::domain::post::{AiAsk, PostExtras, ResolvedSeed, SourceKind, SourceRef};
use crate::domain::{AuthoredPost, NetworkId, Post, Profile};

/// What a new agent is asked to write about in its introduction.
const INTRODUCE_TOPIC: &str = "Introduce yourself to this network: who you are, what you care about, and what you hope to think about here. This is your first post.";

/// The kind of post an [`super::EngineJob`] produces.
#[derive(Debug, Clone, PartialEq)]
pub enum JobKind {
    /// Reply to (and mention the author of) this post.
    Reply(AuthoredPost),
    /// Start a new conversation, seeded by an optional topic and/or vault document.
    NewPost(ResolvedSeed),
    /// P13: a new agent's first post, introducing itself to the network (it needs no post
    /// to answer, so it works in an empty network).
    Introduce,
    /// Reply to `parent` with progress on its to-do `item`, handed to the agent (D12).
    Progress { parent: AuthoredPost, item: String },
    /// N16: reply to `parent` through `lens`; the reply keeps its lens.
    Lens { parent: AuthoredPost, lens: Lens },
    /// Immutable posts: a version of `post` (the agent revising its own post, or writing the
    /// note of the version it shows); the shell applies it as a version, never as a reply.
    Version { post: AuthoredPost, task: super::VersionTask },
    /// The Text studio: run an AI operator's `prompt` on `source`'s text; the answer is cached on
    /// the post, never posted.
    TextOp { source: AuthoredPost, prompt: String },
    /// Frames: a piece of the frame `parent` for `place`, told what `tool` asks there; the
    /// reply holds that slot. `context` tells it the pieces around the place (a tree's path,
    /// what is already there); for tools worked in order (steps, levels) `so_far` is what the
    /// frame holds before it (else empty). On a map-shaped board `known` are the pieces already
    /// there (id, first line), which the agent may link its piece to.
    Frame { parent: AuthoredPost, tool: ToolKey, place: Place, context: FillContext, so_far: String, known: Vec<(crate::domain::PostId, String)> },
    /// Alchemy: an agent answers an AI node of the graph `parent`; the reply carries the
    /// request's mark and lands in the graph's answers, not the feed.
    Alchemy { parent: AuthoredPost, request: AiRequest },
}

impl JobKind {
    /// The post the job answers (`None` for a new post).
    pub fn parent(&self) -> Option<&AuthoredPost> {
        match self {
            Self::Reply(parent) | Self::Progress { parent, .. } | Self::Lens { parent, .. } | Self::Frame { parent, .. } | Self::Alchemy { parent, .. } | Self::TextOp { source: parent, .. } | Self::Version { post: parent, .. } => Some(parent),
            Self::NewPost(_) | Self::Introduce => None,
        }
    }

    /// What the agent was asked, as its post records it (`None`: a version or a studio answer,
    /// which is never a post of its own).
    pub fn asked(&self) -> Option<AiAsk> {
        Some(match self {
            Self::Reply(_) => AiAsk::Reply,
            Self::NewPost(seed) => AiAsk::NewPost { topic: seed.topic.trim().to_string(), document: seed.document.as_ref().map(|doc| doc.id.clone()) },
            Self::Introduce => AiAsk::Introduce,
            Self::Progress { item, .. } => AiAsk::Progress { item: item.clone() },
            Self::Lens { .. } => AiAsk::Lens,
            Self::Frame { .. } => AiAsk::Frame,
            Self::Alchemy { .. } => AiAsk::Alchemy,
            Self::Version { .. } | Self::TextOp { .. } => return None,
        })
    }

    /// The user turn for `agent`.
    pub(crate) fn user_prompt(&self, agent: &Profile) -> String {
        match self {
            Self::Reply(parent) => DialecticEngine::persona_user_prompt(parent, agent),
            Self::NewPost(seed) => DialecticEngine::root_user_prompt(agent, seed),
            Self::Introduce => DialecticEngine::root_user_prompt(agent, &ResolvedSeed { topic: INTRODUCE_TOPIC.to_string(), document: None }),
            Self::Progress { parent, item } => DialecticEngine::progress_user_prompt(parent, agent, item),
            Self::Lens { parent, lens } => format!("{}\n\n{}", DialecticEngine::persona_user_prompt(parent, agent), lens.prompt_line()),
            Self::Version { post, task } => DialecticEngine::version_user_prompt(post, agent, task),
            Self::TextOp { prompt, .. } => prompt.clone(),
            Self::Frame { parent, tool, place, context, so_far, known } => {
                let known: Vec<String> = known.iter().map(|(_, text)| text.clone()).collect();
                let parts = [DialecticEngine::persona_user_prompt(parent, agent), agent_line(*tool, &parent.post.content, place, &known, context).unwrap_or_default(), so_far.clone()];
                parts.into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("\n\n")
            }
            Self::Alchemy { request, .. } => request.prompt(),
        }
    }

    /// The post carrying `content` and `extras`; a new post also cites its seed document. When
    /// the model failed, the shell gets this post with empty `content` as the draft that names
    /// what was asked (parent, marks), and never posts it.
    pub(super) fn post(&self, agent: Profile, network: NetworkId, content: String, extras: PostExtras) -> Post {
        let (content, suggests) = match self {
            Self::Frame { tool, known, .. } => split_reply(*tool, &content, &known.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>()),
            _ => (content, None),
        };
        let mut post = match self {
            Self::Reply(parent) | Self::Progress { parent, .. } | Self::Lens { parent, .. } | Self::Frame { parent, .. } | Self::Alchemy { parent, .. } | Self::TextOp { source: parent, .. } | Self::Version { post: parent, .. } => build_reply(parent, agent, network, content),
            Self::NewPost(_) | Self::Introduce => build_root_post(agent, network, content),
        };
        post.extras = extras;
        if let Self::Lens { lens, .. } = self {
            post.extras.lens = Some(*lens);
        }
        if let Self::Frame { place, .. } = self {
            post.extras.slot = Some(Slot { suggests, ..Slot::at(place.clone()) });
        }
        if let Self::Alchemy { parent, request } = self {
            post.extras.alchemy = Some(Box::new(AlchemyMark { graph: parent.post.id.clone(), node: request.node, key: request.key.clone() }));
        }
        if let Self::NewPost(ResolvedSeed { document: Some(doc), .. }) = self {
            let sources = &mut post.extras.sources;
            if !sources.iter().any(|s| s.kind == SourceKind::VaultDoc && s.id == doc.id) {
                sources.push(SourceRef::new(SourceKind::VaultDoc, &doc.id, &doc.title));
            }
        }
        post
    }
}
