//! What Manage networks lists: every network with what it holds, and the threads, agents and
//! documents of one that can be moved elsewhere.

use super::AppState;
use crate::domain::{Network, NetworkId, Post, PostId, ProfileId};
use jiff::Timestamp;
use std::collections::{HashMap, HashSet};

/// One network and what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkOverview {
    pub network: Network,
    pub is_open: bool,
    /// Every post that is not a canvas (replies, scheduled posts, rules and publications too).
    pub posts: usize,
    pub canvases: usize,
    pub agents: usize,
    /// Personas kept to this network.
    pub personas: usize,
    pub documents: usize,
    pub collections: usize,
    /// The newest post, as a fallback for when it was last opened.
    pub last_post: Option<Timestamp>,
}

impl NetworkOverview {
    /// Whether it holds nothing.
    pub fn is_empty(&self) -> bool {
        self.posts + self.canvases + self.agents + self.personas + self.documents + self.collections == 0
    }
}

/// A thread that can be moved: its first post and how many posts come with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadChoice {
    pub id: PostId,
    pub text: String,
    pub created_at: Timestamp,
    /// Replies and reposts that move with it.
    pub replies: usize,
}

impl AppState {
    /// Every network in order, with what it holds.
    pub fn network_overviews(&self) -> Vec<NetworkOverview> {
        self.networks.iter().map(|network| self.overview_of(network)).collect()
    }

    fn overview_of(&self, network: &Network) -> NetworkOverview {
        let id = &network.id;
        let posts: Vec<&Post> = self.every_post().filter(|post| &post.network_id == id).collect();
        let canvases = posts.iter().filter(|post| post.kind.canvas().is_some()).count();
        let kept: Vec<_> = self.user_profiles.iter().filter(|p| p.network_id.as_ref() == Some(id)).collect();
        let agents = kept.iter().filter(|p| p.is_agent()).count();
        NetworkOverview {
            network: network.clone(),
            is_open: id == &self.active_network_id,
            posts: posts.len() - canvases,
            canvases,
            agents,
            personas: kept.len() - agents,
            documents: self.documents.iter().filter(|doc| &doc.network_id == id).count(),
            collections: self.library.collections.iter().filter(|c| &c.network_id == id).count(),
            last_post: posts.iter().map(|post| post.created_at).max(),
        }
    }

    /// The threads of network `id` that can be moved, newest first: first posts that answer
    /// nothing in the network and are not instant reposts.
    pub fn movable_threads(&self, id: &NetworkId) -> Vec<ThreadChoice> {
        let mut children: HashMap<&PostId, Vec<&PostId>> = HashMap::new();
        for post in self.every_post() {
            let parent = post.reply_to_id.as_ref().or(post.repost_id.as_ref().filter(|_| post.content.is_empty()));
            if let Some(parent) = parent {
                children.entry(parent).or_default().push(&post.id);
            }
        }
        let starts_thread = |post: &&Post| &post.network_id == id && post.reply_to_id.as_ref().is_none_or(|parent| self.get_post(parent).is_none_or(|p| &p.network_id != id)) && !(post.content.is_empty() && post.repost_id.is_some());
        let mut roots: Vec<&Post> = self.posts.iter().filter(starts_thread).collect();
        roots.sort_by_key(|post| std::cmp::Reverse(post.created_at));
        roots.into_iter().map(|root| ThreadChoice { id: root.id.clone(), text: first_line(root), created_at: root.created_at, replies: descendants(&children, &root.id) }).collect()
    }

    /// The agents and personas kept to network `id`, by name.
    pub fn movable_profiles(&self, id: &NetworkId) -> Vec<(ProfileId, String, bool)> {
        self.user_profiles.iter().filter(|p| p.network_id.as_ref() == Some(id)).map(|p| (p.id.clone(), p.name.clone(), p.is_agent())).collect()
    }
}

/// The readable first line of `post`.
fn first_line(post: &Post) -> String {
    crate::domain::post::readable_line(post.content.lines().find(|line| !line.trim().is_empty()).unwrap_or_default())
}

/// How many posts hang below `root` in `children`.
fn descendants(children: &HashMap<&PostId, Vec<&PostId>>, root: &PostId) -> usize {
    let (mut seen, mut stack) = (HashSet::new(), vec![root]);
    while let Some(next) = stack.pop() {
        for child in children.get(next).into_iter().flatten() {
            if seen.insert(*child) {
                stack.push(child);
            }
        }
    }
    seen.len()
}
