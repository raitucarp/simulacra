//! What an engine job generates: a reply to a post, a new top-level post from a seed, a
//! progress reply on a to-do the post's author delegated to the agent (D12), or a reply through a lens (N16).

use super::reply::{build_reply, build_root_post};
use super::DialecticEngine;
use crate::domain::alchemy::{AiRequest, AlchemyMark};
use crate::domain::frames::{agent_line, split_reply, FillContext, Place, Slot, ToolKey};
use crate::domain::post::lens::Lens;
use crate::domain::post::{PostExtras, ResolvedSeed, SourceKind, SourceRef};
use crate::domain::{AuthoredPost, NetworkId, Post, Profile};

/// The kind of post an [`super::EngineJob`] produces.
#[derive(Debug, Clone, PartialEq)]
pub enum JobKind {
    /// Reply to (and mention the author of) this post.
    Reply(AuthoredPost),
    /// Start a new conversation, seeded by an optional topic and/or vault document.
    NewPost(ResolvedSeed),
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
            Self::NewPost(_) => None,
        }
    }

    /// The user turn for `agent`.
    pub(crate) fn user_prompt(&self, agent: &Profile) -> String {
        match self {
            Self::Reply(parent) => DialecticEngine::persona_user_prompt(parent, agent),
            Self::NewPost(seed) => DialecticEngine::root_user_prompt(agent, seed),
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

    /// The offline text used when no model could be reached.
    pub(super) fn heuristic_text(&self, agent: &Profile) -> String {
        match self {
            Self::Reply(parent) | Self::Lens { parent, .. } | Self::Frame { parent, .. } => DialecticEngine::generate_heuristic_text(parent, agent),
            Self::NewPost(seed) => DialecticEngine::generate_heuristic_root_text(agent, seed),
            Self::Progress { item, .. } => DialecticEngine::generate_progress_text(agent, item),
            Self::Version { post, task } => DialecticEngine::version_heuristic_text(post, agent, task),
            Self::Alchemy { request, .. } => request.offline_answer(),
            Self::TextOp { .. } => String::new(), // never cached: a failed run asks again
        }
    }

    /// The post carrying `content` and `extras`; a new post also cites its seed document.
    pub(super) fn post(&self, agent: Profile, network: NetworkId, content: String, extras: PostExtras) -> Post {
        let (content, suggests) = match self {
            Self::Frame { tool, known, .. } => split_reply(*tool, &content, &known.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>()),
            _ => (content, None),
        };
        let mut post = match self {
            Self::Reply(parent) | Self::Progress { parent, .. } | Self::Lens { parent, .. } | Self::Frame { parent, .. } | Self::Alchemy { parent, .. } | Self::TextOp { source: parent, .. } | Self::Version { post: parent, .. } => build_reply(parent, agent, network, content),
            Self::NewPost(_) => build_root_post(agent, network, content),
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
