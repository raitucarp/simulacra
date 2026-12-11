//! Rules in the shell (if-then posts): after each change the rules it set off run, timed
//! rules run on the heartbeat, and what only the shell can do is done here: asking an agent
//! to reply, filing in a collection and notifying. Agent replies a rule asked for wait
//! through quiet hours, a missing key, a backing-off engine and busy agents, and start on a
//! later heartbeat.

use super::super::view::AppView;
use crate::agent::JobKind;
use crate::domain::data::saved::ItemRef;
use crate::domain::preferences::ToastKind;
use crate::domain::rules::UndoStep;
use crate::domain::{PostId, Profile};
use crate::state::store::{RuleAsk, RuleOutcome, ShellStep};
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use jiff::Timestamp;
use std::collections::HashMap;

impl AppView {
    /// The names of the collections each filed post is in.
    pub(in crate::ui::features::shell) fn filed_names(&self) -> HashMap<PostId, Vec<String>> {
        let mut filed: HashMap<PostId, Vec<String>> = HashMap::new();
        for entry in &self.data.shelf.entries {
            let (ItemRef::Post(post), Some(collection)) = (&entry.item, self.state.library.collection(&entry.collection)) else { continue };
            filed.entry(post.clone()).or_default().push(collection.name.clone());
        }
        filed
    }

    /// Runs the rules the latest changes set off (on render, once something was noted).
    pub(in crate::ui::features::shell) fn sync_rules(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paused = self.state.preferences().agents.rules_paused;
        if paused != self.state.rules.is_paused() {
            self.state.rules.set_paused(paused);
        }
        if !self.state.rules.has_pending() {
            return;
        }
        let filed = self.filed_names();
        let outcomes = self.state.settle_rules(Timestamp::now(), &|post| filed.get(post).cloned().unwrap_or_default());
        self.carry_out_rules(outcomes, window, cx);
    }

    /// The heartbeat's part: timed rules that are due, and agent replies that waited.
    pub(in crate::ui::features::shell) fn rules_tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let filed = self.filed_names();
        let tz = jiff::tz::TimeZone::system();
        let outcomes = self.state.tick_rules(Timestamp::now(), &tz, &|post| filed.get(post).cloned().unwrap_or_default());
        self.carry_out_rules(outcomes, window, cx);
        for ask in self.state.rules.take_waiting() {
            self.ask_for_rule(ask, window, cx);
        }
    }

    fn carry_out_rules(&mut self, outcomes: Vec<RuleOutcome>, window: &mut Window, cx: &mut Context<Self>) {
        if outcomes.is_empty() {
            return;
        }
        for outcome in &outcomes {
            for step in &outcome.shell {
                match step {
                    ShellStep::AskAgent { agent, post } => self.ask_for_rule(RuleAsk { agent: agent.clone(), post: post.clone(), cause: outcome.cause.clone() }, window, cx),
                    ShellStep::File { post, collection } => self.file_for_rule(&outcome.run, post, collection),
                    ShellStep::Notify { text } => self.toast(ToastKind::RuleRan, Notification::info(text.clone()), window, cx),
                }
            }
        }
        super::rules_report::report_rule_runs(self, &outcomes, window, cx);
        cx.notify();
    }

    /// Files `post` in the collection named `name` (made when missing), without a toast.
    fn file_for_rule(&mut self, run: &str, post: &PostId, name: &str) {
        let Some(collection) = self.state.ensure_collection(name) else { return };
        let item = ItemRef::Post(post.clone());
        if self.data.shelf.entries.iter().any(|e| e.collection == collection && e.item == item) {
            return;
        }
        let entries = &self.data.shelf.entries;
        let entry = crate::domain::data::saved::CollectionEntry { position: crate::domain::data::saved::next_position(entries, &collection), collection, item, note: String::new(), added_at: crate::time::now() };
        if let Some(vault) = self.state.db.as_ref() {
            let _ = vault.save_collection_entries(vec![entry.clone()]);
        }
        self.data.shelf.entries.push(entry);
        self.state.note_filed(post, name);
        self.state.add_rule_undo(run, UndoStep::Unfile { post: post.clone(), collection: name.to_string() });
    }

    /// Takes `post` back out of the collection named `name` (a rule run being undone).
    pub(in crate::ui::features::shell) fn unfile_for_rule(&mut self, post: &PostId, name: &str, cx: &mut Context<Self>) {
        let Some(collection) = self.state.library.collection_by_name(&self.state.active_network_id, name).map(|c| c.id.clone()) else { return };
        self.remove_entry(&collection, ItemRef::Post(post.clone()), cx);
    }

    /// The agents that may answer `ask`: the one it names, or every agent of the post's
    /// network, each with a key and not backing off.
    fn agents_for(&self, ask: &RuleAsk) -> Vec<Profile> {
        let Some(network) = self.state.get_post(&ask.post).map(|post| post.network_id.clone()) else { return Vec::new() };
        let named = |agent: &&Profile| ask.agent.as_ref().is_none_or(|id| *id == agent.id);
        let able = |agent: &&Profile| agent.is_agent() && agent.network_id.as_ref().is_none_or(|n| *n == network) && self.engine_allowed(agent);
        self.state.user_profiles.iter().filter(named).filter(able).cloned().collect()
    }

    /// Asks an agent to reply for a rule, or keeps the ask for a later heartbeat.
    fn ask_for_rule(&mut self, ask: RuleAsk, window: &mut Window, cx: &mut Context<Self>) {
        let Some(post) = self.state.get_post(&ask.post).cloned() else { return };
        let quiet = self.state.preferences().agents.is_quiet_at(crate::time::local_now().hour() as u32);
        if !self.within_reply_depth(&post) {
            return; // P12: a thread this deep is left for the user
        }
        let held = quiet || !self.pace_has_room(); // P12: the rate limit
        let agents = if held { Vec::new() } else { self.agents_for(&ask) };
        let Some(agent) = agents.into_iter().find(|agent| self.scheduler.queue.start_now(&agent.id)) else {
            return self.state.rules.wait_ask(ask);
        };
        self.state.rules.expect_reply(agent.id.clone(), ask.post.clone(), ask.cause);
        let parent = self.state.authored(&post);
        self.spawn_standing(agent, JobKind::Reply(parent), post.network_id, window, cx);
    }
}
