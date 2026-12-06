//! Saving, editing, switching and deleting rules. A rule is a post of the rule kind, written
//! by the user's current identity in the active network; its text is the rule as a
//! sentence. Editing it makes a new version, as any post's edit does.

use super::super::post_versions::{next_version, VersionStep};
use super::super::{require_persona, AppState};
use crate::domain::data::history::Bump;
use crate::domain::post::PostKind;
use crate::domain::rules::RuleSpec;
use crate::domain::{Post, PostId};
use crate::error::{AppError, Result};
use jiff::Timestamp;

fn missing(id: &PostId) -> AppError {
    AppError::DatabaseError(format!("rule '{id}' not found"))
}

impl AppState {
    /// Saves `spec` as a new rule post reading `sentence`.
    pub fn save_rule(&mut self, spec: RuleSpec, sentence: &str) -> Result<PostId> {
        let author = self.current_profile_or_err()?;
        require_persona(&author)?;
        let id = Self::new_post_id();
        let mut post = Post::create_with_attachments(id.clone(), self.active_network_id.clone(), author.id, sentence, None, None, None, None, None)?;
        post.kind = PostKind::Rule(Box::new(spec));
        if let Some(db) = self.db.as_ref() {
            db.save_post(&post)?;
        }
        self.rules.posts.insert(0, post);
        Ok(id)
    }

    /// Saves `spec` reading `sentence` as the next version of rule `id`.
    pub fn update_rule(&mut self, id: &PostId, spec: RuleSpec, sentence: &str, now: Timestamp) -> Result<()> {
        let position = self.rules.posts.iter().position(|post| &post.id == id).ok_or_else(|| missing(id))?;
        let current = self.rules.posts[position].clone();
        let mut edited = Post { content: sentence.trim().to_string(), kind: PostKind::Rule(Box::new(spec)), ..current.clone() };
        let revisions = self.post_revisions(id);
        let bump = Bump::between(&current.content, &edited.content);
        let kept = next_version(&current, &mut edited, VersionStep { bump, note: String::new(), base: None }, &revisions, now);
        if let Some(db) = self.db.as_ref() {
            db.commit_post_version(edited.clone(), kept, None)?;
        }
        self.rules.posts[position] = edited;
        Ok(())
    }

    /// Switches rule `id` on or off (no new version).
    pub fn set_rule_enabled(&mut self, id: &PostId, enabled: bool) -> Result<()> {
        let post = self.rules.posts.iter_mut().find(|post| &post.id == id).ok_or_else(|| missing(id))?;
        if let PostKind::Rule(spec) = &mut post.kind {
            spec.enabled = enabled;
        }
        match self.db.as_ref() {
            Some(db) => db.save_post(post),
            None => Ok(()),
        }
    }

    /// Switches every rule watching `post` on or off (no new versions); how many changed.
    pub fn set_rules_on_post(&mut self, post: &PostId, enabled: bool) -> Result<usize> {
        let changing: Vec<PostId> = self.rules.rules().filter(|(_, spec)| spec.enabled != enabled && spec.scope == crate::domain::rules::RuleScope::Watch(post.clone())).map(|(rule, _)| rule.id.clone()).collect();
        for rule in &changing {
            self.set_rule_enabled(rule, enabled)?;
        }
        Ok(changing.len())
    }

    /// Deletes rule `id` and its runs (what the runs wrote stays).
    pub fn delete_rule(&mut self, id: &PostId) -> Result<()> {
        let position = self.rules.posts.iter().position(|post| &post.id == id).ok_or_else(|| missing(id))?;
        if let Some(db) = self.db.as_ref() {
            db.delete_post_with_reposts(id)?;
            db.delete_rule_runs(id.clone())?;
        }
        self.rules.posts.remove(position);
        self.rules.log.forget(id);
        Ok(())
    }
}
