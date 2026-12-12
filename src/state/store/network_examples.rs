//! "Remove example content" (U-59): the sample posts, agents and documents that came with the
//! app, the posts those agents wrote since, and every sample network left empty by that, go to
//! the Trash as one item. The user's own posts and personas stay, and so does the open network
//! (renamed, it becomes the user's own). The item puts it all back for its keeping period.

use super::network_moves::no_vault;
use super::AppState;
use crate::domain::trash::TrashItem;
use crate::domain::{NetworkId, Post, PostId, ProfileId, ProfileRole};
use crate::error::{AppError, Result};
use crate::state::seed::{seed_documents, seed_networks, seed_posts, seed_profiles, SEED_PUBLICATION_ID};
use crate::storage::BundleSpec;
use jiff::Timestamp;
use std::collections::BTreeSet;

/// The example content still in the vault.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExamplePlan {
    pub posts: Vec<PostId>,
    pub documents: Vec<String>,
    /// Sample agents, and sample personas kept to one network that were never written as.
    pub agents: Vec<ProfileId>,
    /// Sample networks that are empty once the rest is out (never the open one).
    pub networks: Vec<NetworkId>,
}

impl ExamplePlan {
    /// Whether there is nothing left to remove.
    pub fn is_empty(&self) -> bool {
        self.posts.is_empty() && self.documents.is_empty() && self.agents.is_empty() && self.networks.is_empty()
    }
}

impl AppState {
    /// What "Remove example content" would take out now.
    pub fn example_content(&self) -> ExamplePlan {
        let seed_agents: BTreeSet<ProfileId> = seed_profiles().into_iter().filter(|p| p.is_agent()).map(|p| p.id).collect();
        let seed_posts: BTreeSet<PostId> = seed_posts().into_iter().map(|post| post.id).chain([PostId::new(SEED_PUBLICATION_ID)]).collect();
        let example = |post: &Post| seed_posts.contains(&post.id) || seed_agents.contains(&post.author_id);
        let mut posts: BTreeSet<PostId> = self.every_post().filter(|post| example(post)).map(|post| post.id.clone()).collect();
        let reposts: Vec<PostId> = self.every_post().filter(|p| p.content.is_empty() && p.repost_id.as_ref().is_some_and(|t| posts.contains(t))).map(|p| p.id.clone()).collect();
        posts.extend(reposts);
        let seed_docs: BTreeSet<String> = seed_documents().into_iter().map(|doc| doc.id).collect();
        let documents: Vec<String> = self.documents.iter().filter(|doc| seed_docs.contains(&doc.id)).map(|doc| doc.id.clone()).collect::<BTreeSet<_>>().into_iter().collect();
        let mut agents: Vec<ProfileId> = self.user_profiles.iter().filter(|p| seed_agents.contains(&p.id)).map(|p| p.id.clone()).collect();
        agents.extend(self.sample_personas(&posts));
        let mut plan = ExamplePlan { posts: posts.into_iter().collect(), documents, agents, networks: Vec::new() };
        plan.networks = seed_networks().into_iter().map(|network| network.id).filter(|id| self.empties(id, &plan)).collect();
        plan
    }

    /// The sample personas kept to one network that the user never wrote as (outside the
    /// example `posts`) and is not writing as now.
    fn sample_personas(&self, posts: &BTreeSet<PostId>) -> Vec<ProfileId> {
        let seeds: BTreeSet<ProfileId> = seed_profiles().into_iter().filter(|p| p.is_human_persona() && p.network_id.is_some()).map(|p| p.id).collect();
        let wrote = |id: &ProfileId| self.every_post().any(|post| &post.author_id == id && !posts.contains(&post.id));
        self.user_profiles.iter().filter(|p| seeds.contains(&p.id) && p.id != self.active_profile_id && p.role != ProfileRole::UserPrimary && !wrote(&p.id)).map(|p| p.id.clone()).collect()
    }

    /// Whether sample network `id` exists, is not open, and holds nothing once `plan` is out.
    fn empties(&self, id: &NetworkId, plan: &ExamplePlan) -> bool {
        let exists = self.networks.iter().any(|network| &network.id == id) && &self.active_network_id != id;
        let posts_left = self.every_post().any(|post| &post.network_id == id && !plan.posts.contains(&post.id));
        let documents_left = self.documents.iter().any(|doc| &doc.network_id == id && !plan.documents.contains(&doc.id));
        let profiles_left = self.user_profiles.iter().any(|p| p.network_id.as_ref() == Some(id) && !plan.agents.contains(&p.id));
        exists && !posts_left && !documents_left && !profiles_left
    }

    /// Puts the example content in the Trash at `now` as one item; the item.
    pub fn remove_example_content(&mut self, now: Timestamp) -> Result<TrashItem> {
        let plan = self.example_content();
        if plan.is_empty() {
            return Err(AppError::DatabaseError("no example content left".into()));
        }
        let vault = self.db.clone().ok_or_else(no_vault)?;
        let seeds = seed_profiles().into_iter().map(|profile| profile.id).collect();
        let spec = BundleSpec { networks: plan.networks, posts: plan.posts, documents: plan.documents, profiles: plan.agents, examples_from: Some(self.active_network_id.clone()), seeds, at: now };
        let item = vault.trash_bundle(spec)?;
        self.reload_from_vault()?;
        Ok(item)
    }
}
