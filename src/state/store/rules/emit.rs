//! Noting what happens to posts. Each store method that changes a post notes it here, once
//! it changed; nothing is noted while no rule could run, and rule posts are never noted.

use super::super::AppState;
use crate::domain::profile::ProfileRole;
use crate::domain::rules::{ActorKind, Happening, PostEvent, RuleCause};
use crate::domain::{Post, PostId, ProfileId};
use jiff::Timestamp;

impl AppState {
    /// Who `author` is, as rules see it.
    pub(crate) fn actor_kind(&self, author: &ProfileId) -> ActorKind {
        match self.find_author(author).map(|profile| &profile.role) {
            Some(ProfileRole::Agent { .. }) => ActorKind::Agent(author.clone()),
            _ => ActorKind::Me,
        }
    }

    /// Notes that `post` was filed in the collection `name`.
    pub fn note_filed(&mut self, post: &PostId, name: &str) {
        self.note_change(Happening::Filed(name.trim().to_string()), post);
    }

    /// Notes `happening` to `post`, done by the user (or by the rule being carried out).
    pub(crate) fn note_change(&mut self, happening: Happening, post: &PostId) {
        self.note(happening, post, ActorKind::Me, None);
    }

    fn note(&mut self, happening: Happening, post: &PostId, actor: ActorKind, cause: Option<RuleCause>) {
        if !self.rules.listening() {
            return;
        }
        let Some(network) = self.get_post(post).map(|p| p.network_id.clone()) else { return };
        let cause = cause.or_else(|| self.rules.cause.clone());
        self.rules.pending.push_back(PostEvent { happening, post: post.clone(), network, actor, cause, at: Timestamp::now() });
    }

    /// A reply by an agent that a rule asked for: marked as the rule's, with the run's cause.
    pub(in crate::state::store) fn claim_rule_reply(&mut self, mut reply: Post) -> (Post, Option<RuleCause>) {
        let cause = reply.reply_to_id.as_ref().and_then(|parent| self.rules.claim_reply(&reply.author_id, parent));
        if let Some(cause) = &cause {
            reply.extras.by_rule = Some(cause.rule.clone());
        }
        (reply, cause)
    }

    /// Notes a new post: it was written, its parent got a reply, the post it quotes was quoted,
    /// the posts it links were linked, and each of its tags was added.
    pub(in crate::state::store) fn note_new_post(&mut self, post: &Post, cause: Option<RuleCause>) {
        if !self.rules.listening() || post.kind.rule().is_some() {
            return;
        }
        let actor = self.actor_kind(&post.author_id);
        let mut notes = vec![(Happening::Written, post.id.clone())];
        notes.extend(post.reply_to_id.clone().map(|parent| (Happening::Replied, parent)));
        notes.extend(post.quote_id.clone().map(|quoted| (Happening::Quoted, quoted)));
        notes.extend(post.linked_posts.iter().map(|linked| (Happening::Linked, linked.clone())));
        notes.extend(Post::parse_hashtags(&post.content).iter().map(|tag| (Happening::Tagged(crate::domain::rules::plain_tag(tag)), post.id.clone())));
        for (happening, target) in notes {
            self.note(happening, &target, actor.clone(), cause.clone());
        }
    }

    /// Notes an edit of `post` from `before`: it was edited, and each tag it did not have was added.
    pub(in crate::state::store) fn note_edit(&mut self, post: &PostId, before: &str) {
        let Some(after) = self.get_post(post).map(|p| p.content.clone()) else { return };
        let had: Vec<String> = Post::parse_hashtags(before).iter().map(|tag| crate::domain::rules::plain_tag(tag)).collect();
        self.note_change(Happening::Edited, post);
        for tag in Post::parse_hashtags(&after).iter().map(|tag| crate::domain::rules::plain_tag(tag)) {
            if !had.contains(&tag) {
                self.note_change(Happening::Tagged(tag), post);
            }
        }
    }
}
