//! Alchemy graphs in the store. A graph is a post of the alchemy kind (its text the title,
//! its spec in `kind_json`), so it is versioned, searchable and filed like any post; graphs
//! stay off the timeline. Running a graph writes its outputs as new posts that link back to
//! their sources and carry the graph's mark.

mod frames;
mod library;
mod publish;
#[cfg(test)]
mod tests;

pub use frames::FramePieces;
pub(super) use frames::board_order; // a frame board's history reads its pieces in the same order
pub use library::AlchemyLibrary;

use super::{require_persona, AppState};
use crate::domain::alchemy::{ai_upstream, AlchemyMark, AlchemySpec, OutputAction, Writing};
use crate::domain::post::{AiAsk, MadeWithAi};
use crate::domain::post::{PostKind, MAX_POST_CHARS};
use crate::domain::thread::split_into_thread;
use crate::domain::{Post, PostId, ProfileId};
use crate::error::{AppError, Result};

/// Most sources a written post links back to.
const MAX_LINKED_SOURCES: usize = 12;

fn missing(id: &PostId) -> AppError {
    AppError::DatabaseError(format!("alchemy graph '{id}' not found"))
}

impl AppState {
    /// Starts a graph titled `title` holding `spec`.
    pub fn start_alchemy(&mut self, title: &str, spec: AlchemySpec) -> Result<PostId> {
        let author = self.current_profile_or_err()?;
        require_persona(&author)?;
        let id = Self::new_post_id();
        let mut post = Post::create_with_attachments(id.clone(), self.active_network_id.clone(), author.id, title, None, None, None, None, None)?;
        post.kind = PostKind::Alchemy(Box::new(spec));
        self.commit_post(post)?;
        Ok(id)
    }

    /// The graph post `id` and its spec.
    pub fn alchemy(&self, id: &PostId) -> Option<(&Post, &AlchemySpec)> {
        self.get_post(id).and_then(|post| post.kind.alchemy().map(|spec| (post, spec)))
    }

    /// The active network's graphs, newest first.
    pub fn alchemies(&self) -> impl Iterator<Item = &Post> {
        self.current_network_posts().filter(|post| post.kind.alchemy().is_some())
    }

    /// Saves `spec` as graph `id`'s spec (no new version: the title is what versions follow).
    pub fn save_alchemy(&mut self, id: &PostId, spec: AlchemySpec) -> Result<()> {
        self.change_alchemy(id, |stored| *stored = spec)
    }

    /// Keeps an agent's `answer` to the request cached under `key` in graph `id`. A blank
    /// answer (a failed call) is never cached, so the node can be asked again.
    pub fn store_alchemy_answer(&mut self, id: &PostId, key: &str, answer: &str) -> Result<()> {
        if answer.trim().is_empty() {
            return Ok(());
        }
        self.change_alchemy(id, |spec| {
            spec.answers.insert(key.to_string(), answer.trim().to_string());
        })
    }

    fn change_alchemy(&mut self, id: &PostId, change: impl FnOnce(&mut AlchemySpec)) -> Result<()> {
        let position = self.post_position(id).ok_or_else(|| missing(id))?;
        let PostKind::Alchemy(spec) = &mut self.posts[position].kind else { return Err(missing(id)) };
        change(spec);
        match &self.db {
            Some(db) => db.save_post(&self.posts[position]),
            None => Ok(()),
        }
    }

    /// Writes one output of graph `graph` as the current profile's posts; returns the new
    /// posts, first the one a collection files (a preview writes nothing).
    pub fn write_alchemy(&mut self, graph: &PostId, writing: &Writing) -> Result<Vec<PostId>> {
        let (_, spec) = self.alchemy(graph).ok_or_else(|| missing(graph))?;
        let made = ai_upstream(spec, writing.node).map(|agent| MadeWithAi::of(AiAsk::Alchemy).by(agent.map(ProfileId::new))); // U-15
        let mark = AlchemyMark { graph: graph.clone(), node: writing.node, key: String::new() };
        let chunks: Vec<String> = writing.texts.iter().flat_map(|text| split_into_thread(text, MAX_POST_CHARS)).collect();
        let mut parent = match &writing.action {
            OutputAction::Preview => return Ok(Vec::new()),
            OutputAction::Reply(post) => Some(self.get_post(post).ok_or_else(|| missing(post))?.id.clone()),
            _ => None,
        };
        let mut written = Vec::new();
        for chunk in chunks {
            let id = self.write_marked(&chunk, parent.clone(), (&mark, made.as_ref()), &writing.sources)?;
            parent = Some(id.clone());
            written.push(id);
        }
        Ok(written)
    }

    fn write_marked(&mut self, text: &str, parent: Option<PostId>, (mark, made): (&AlchemyMark, Option<&MadeWithAi>), sources: &[PostId]) -> Result<PostId> {
        let author = self.current_profile_or_err()?;
        require_persona(&author)?;
        let id = Self::new_post_id();
        let mut post = Post::create_with_attachments(id.clone(), self.active_network_id.clone(), author.id, text, None, None, parent, None, None)?;
        for source in sources.iter().take(MAX_LINKED_SOURCES) {
            if !post.linked_posts.contains(source) {
                post.linked_posts.push(source.clone());
            }
        }
        post.extras.alchemy = Some(Box::new(mark.clone()));
        post.extras.made = made.cloned().map(Box::new);
        self.commit_post(post)?;
        Ok(id)
    }
}
