//! Agents and versions in the shell (immutable posts): asking a post's agent to revise it
//! ("Ask author to revise ›"), an agent rethinking one of its posts on its own (Settings ›
//! Writing), an agent writing a version's missing note, and applying what comes back as a
//! version, never as a reply. Every ask goes through the generation queue and its gates.

use super::super::versions_host::VersionAsk;
use super::super::view::AppView;
use super::failed_runs::Asked;
use super::spend_agents::SpendOrigin;
use super::SpendResume;
use crate::agent::{JobKind, VersionTask};
use crate::domain::data::history::stream::split_changelog;
use crate::domain::{AuthoredPost, Post, PostId, Profile, ProfileId};
use crate::ui::features::data::{tr, ReviseFocus};
use gpui_kit::*;
use jiff::{SignedDuration, Timestamp};
use rust_i18n::t;

/// An agent rethinks a post on its own at most this often in a session.
const AUTONOMOUS_GAP: SignedDuration = SignedDuration::from_hours(24);

/// `text` without the mentions a reply opens with.
fn without_leading_mentions(text: &str) -> String {
    let mut rest = text.trim_start();
    while let Some(after) = rest.strip_prefix('@') {
        rest = after.split_once(char::is_whitespace).map_or("", |(_, tail)| tail).trim_start();
    }
    rest.trim().to_string()
}

impl AppView {
    /// Starts `agent`'s version job on `post`, started by `origin`: `None` when the agent is
    /// busy, has no engine ready or may not read the post; `Some(false)` when the job was
    /// refused before it ran (P12: already told why).
    fn launch_version_job(&mut self, agent: Profile, post: &Post, (task, ask): (VersionTask, VersionAsk), origin: SpendOrigin, window: &mut Window, cx: &mut Context<Self>) -> Option<bool> {
        if !self.engine_allowed(&agent) || !self.state.may_read(&agent.id, post) || !self.scheduler.queue.start_now(&agent.id) {
            return None;
        }
        let authored = AuthoredPost::new(post.clone(), self.state.author_of(post).clone());
        self.versions.asks.insert(agent.id.clone(), ask);
        Some(self.spawn_generation_as(agent, Asked { kind: JobKind::Version { post: authored, task }, network: post.network_id.clone(), retry: false, origin }, window, cx))
    }

    /// A version the user asked `agent` for: asked like any request first (P12), then started,
    /// with a notice saying so (`asked_key`) or that the agent is busy.
    fn ask_for_version(&mut self, agent: Profile, post: &Post, job: (VersionTask, VersionAsk), (asked_key, again): (&str, SpendResume), window: &mut Window, cx: &mut Context<Self>) {
        let kind = JobKind::Version { post: AuthoredPost::new(post.clone(), self.state.author_of(post).clone()), task: job.0.clone() };
        if self.confirm_spend(self.agent_estimate(&agent, &kind, &post.network_id), again, cx) {
            return;
        }
        let name = agent.name.clone();
        let text = match self.launch_version_job(agent, post, job, SpendOrigin::Asked, window, cx) {
            Some(true) => t!(asked_key, name = name.as_str()).to_string(),
            Some(false) => return,
            None => t!("versions.agent_busy", name = name.as_str()).to_string(),
        };
        self.notify_data(text, window, cx);
    }

    /// "Ask author to revise ›": the post's agent writes a revised version with `focus`.
    pub(in crate::ui::features::shell) fn ask_for_revision(&mut self, id: &PostId, focus: ReviseFocus, window: &mut Window, cx: &mut Context<Self>) {
        let Some(post) = self.state.get_post(id).cloned() else { return };
        let agent = self.state.author_of(&post).clone();
        if !agent.is_agent() {
            return;
        }
        let job = (VersionTask::Revise(focus.key().to_string()), VersionAsk::Revise { post: id.clone(), focus });
        let again = id.clone();
        self.ask_for_version(agent, &post, job, ("versions.asked_revise", Box::new(move |this, window, cx| this.ask_for_revision(&again, focus, window, cx))), window, cx);
    }

    /// An agent (the post's own, else the network's first) writes the missing note of the
    /// version the post `id` shows.
    pub(in crate::ui::features::shell) fn ask_for_note(&mut self, id: &PostId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(post) = self.state.get_post(id).cloned() else { return };
        let Some(parent) = post.extras.head.as_ref().and_then(|head| head.parent.clone()) else { return };
        let before = self.state.post_revisions(id).into_iter().find(|r| r.id == parent).map(|r| r.content).unwrap_or_default();
        let network = &self.state.active_network_id;
        let author = Some(self.state.author_of(&post).clone()).filter(Profile::is_agent);
        let Some(agent) = author.or_else(|| self.state.user_profiles.iter().find(|p| p.is_agent() && p.network_id.as_ref().is_none_or(|n| n == network)).cloned()) else { return };
        let again = id.clone();
        let job = (VersionTask::Note { before }, VersionAsk::Note { post: id.clone() });
        self.ask_for_version(agent, &post, job, ("versions.asked_note", Box::new(move |this, window, cx| this.ask_for_note(&again, window, cx))), window, cx);
    }

    /// With "Agents revise their own posts" on, the due agent `id` now and then rethinks one
    /// of its answered posts instead of replying. Whether it started.
    pub(super) fn autonomous_revision(&mut self, id: &ProfileId, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let now = Timestamp::now();
        let recent = self.versions.revised_at.get(id).is_some_and(|at| now.duration_since(*at) < AUTONOMOUS_GAP);
        if !self.state.preferences().writing.agent_revisions || recent {
            return false;
        }
        let Some(agent) = self.state.user_profiles.iter().find(|p| &p.id == id && p.is_agent()).cloned() else { return false };
        let Some(post) = self.state.revisable_post(id, now).and_then(|post| self.state.get_post(&post).cloned()) else { return false };
        self.scheduler.queue.complete(id); // its heartbeat slot becomes the revision's
        self.versions.revised_at.insert(id.clone(), now);
        let job = (VersionTask::Revise(ReviseFocus::Answer.key().to_string()), VersionAsk::Revise { post: post.id.clone(), focus: ReviseFocus::Answer });
        self.launch_version_job(agent, &post, job, SpendOrigin::Standing, window, cx) == Some(true)
    }

    /// Applies `reply` as the version `agent_id` was asked for; `false` when it was not asked
    /// for one (the reply is then an ordinary reply).
    pub(super) fn finish_version_ask(&mut self, agent_id: &ProfileId, reply: &Post, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let asked = |ask: &VersionAsk| match ask {
            VersionAsk::Revise { post, .. } | VersionAsk::Note { post } => reply.reply_to_id.as_ref() == Some(post),
        };
        let Some(ask) = self.versions.asks.get(agent_id).filter(|ask| asked(ask)).cloned() else { return false };
        self.versions.asks.remove(agent_id);
        let text = without_leading_mentions(&reply.content);
        let (post, done) = match ask {
            VersionAsk::Revise { post, .. } => {
                let (body, note) = split_changelog(&text);
                let done = self.state.agent_revise_post(&post, &body, &note, Timestamp::now()).map(|kept| kept.is_some());
                (post, done.map(|revised| revised.then(|| tr("versions.revised"))))
            }
            VersionAsk::Note { post } => {
                let head = self.state.get_post(&post).and_then(|p| p.extras.head.clone());
                let done = head.map_or(Ok(false), |head| self.state.set_head_note(&post, &head.id, &text));
                self.versions.epoch += 1;
                (post, done.map(|written| written.then(|| tr("versions.note_written"))))
            }
        };
        match done {
            Ok(Some(text)) => {
                *self.data.revision_counts.entry(post.as_str().to_string()).or_default() += usize::from(text == tr("versions.revised"));
                self.notify_data(text, window, cx);
            }
            Ok(None) => {}
            Err(err) => self.fail_data(err.to_string(), window, cx),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn leading_mentions_are_dropped() {
        assert_eq!(super::without_leading_mentions("@ada @bo  Attention is waiting."), "Attention is waiting.");
        assert_eq!(super::without_leading_mentions("No mention @here."), "No mention @here.");
    }
}
