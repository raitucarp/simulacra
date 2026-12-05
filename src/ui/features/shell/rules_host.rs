//! The Rules screen in the shell (if-then posts): what it lists, the rule being written, and
//! its events: switch, edit, delete, undo a run, pause every rule.

use super::binder::Binder;
use super::rules_draft::RuleDraft;
use super::view::AppView;
use crate::domain::rules::{title_of, RecipeKey, RuleSpec};
use crate::domain::{PostId, ProfileId};
use crate::state::NavigationTab;
use crate::ui::features::rules::sentence::{action, names_of, sentence};
use crate::ui::features::rules::{render_rules_page, DraftView, RecipeCard, RuleRow, RulesEvent, RulesTab, RulesView, RunRow};
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;
use std::rc::Rc;

/// Most runs the History tab lists.
const HISTORY_LIMIT: usize = 200;

/// What the Rules screen keeps for the session.
#[derive(Default)]
pub struct RulesHost {
    pub tab: RulesTab,
    pub draft: Option<RuleDraft>,
}

impl AppView {
    fn first_line(&self, post: &PostId) -> Option<String> {
        self.state.get_post(post).map(|post| title_of(&post.content))
    }

    fn rule_rows(&self) -> Vec<RuleRow> {
        let (names, log) = (names_of(&self.state), self.state.rules.log());
        let watched = |spec: &RuleSpec| match &spec.scope {
            crate::domain::rules::RuleScope::Watch(post) => self.first_line(post),
            crate::domain::rules::RuleScope::Matching => None,
        };
        let row = |(post, spec): (&crate::domain::Post, &RuleSpec)| RuleRow { id: post.id.clone(), sentence: sentence(&names, spec), enabled: spec.enabled, last_ran: log.last_run(&post.id), runs: log.of_rule(&post.id).count(), watched: watched(spec) };
        self.state.rules.rules().map(row).collect()
    }

    fn recipe_cards(&self) -> Vec<RecipeCard> {
        let (names, now, tz) = (names_of(&self.state), Timestamp::now(), jiff::tz::TimeZone::system());
        let card = |key: &RecipeKey| {
            let words = |word: &str| crate::ui::features::data::tr(&format!("rules.recipe.{}.{word}", key.key()));
            RecipeCard { key: *key, name: crate::ui::features::data::tr(&format!("rules.recipe.{}.name", key.key())), sentence: sentence(&names, &key.spec(&words, now, &tz)) }
        };
        RecipeKey::ALL.iter().map(card).collect()
    }

    fn run_rows(&self) -> Vec<RunRow> {
        let names = names_of(&self.state);
        let rule_words = |rule: &PostId| self.state.rules.get(rule).and_then(|post| post.kind.rule().map(|spec| sentence(&names, spec))).unwrap_or_else(|| t!("rules.deleted_rule").to_string());
        let row = |run: &crate::domain::rules::RuleRun| RunRow {
            id: run.id.clone(),
            at: run.at,
            rule: rule_words(&run.rule),
            post: run.post.as_ref().and_then(|post| self.first_line(post).map(|first| (post.clone(), first))),
            done: run.done.iter().map(|a| action(&names, a)).collect(),
            skipped: run.skipped.len(),
            can_undo: run.can_undo(),
            undone: run.undone,
        };
        self.state.rules.log().all().iter().rev().take(HISTORY_LIMIT).map(row).collect()
    }

    /// The agents of the active network, and their names.
    fn rule_agents(&self) -> (Vec<ProfileId>, Vec<String>) {
        let network = &self.state.active_network_id;
        let agents = self.state.user_profiles.iter().filter(|p| p.is_agent() && p.network_id.as_ref().is_none_or(|n| n == network));
        agents.map(|p| (p.id.clone(), p.name.clone())).unzip()
    }

    fn draft_view<'a>(&'a self, draft: &'a RuleDraft) -> DraftView<'a> {
        let (agents, agent_names) = self.rule_agents();
        let names = names_of(&self.state);
        let preview = draft.preview.as_ref().map(|spec| sentence(&names, spec)).map_err(|key| t!(*key).to_string());
        let watched = match &draft.spec.scope {
            crate::domain::rules::RuleScope::Watch(post) => self.first_line(post),
            crate::domain::rules::RuleScope::Matching => None,
        };
        DraftView { editing: draft.editing.is_some(), spec: &draft.spec, when_field: &draft.when_field, condition_fields: &draft.condition_fields, action_fields: &draft.action_fields, preview, tried: draft.tried.as_deref(), agents, agent_names, watched, now: Timestamp::now() }
    }

    /// The Rules screen as it stands.
    pub(super) fn rules_page(&self, bind: &Binder) -> AnyElement {
        let draft = self.rules.draft.as_ref().map(|draft| self.draft_view(draft));
        let view = RulesView { tab: self.rules.tab, rules: self.rule_rows(), recipes: self.recipe_cards(), runs: self.run_rows(), paused: self.state.preferences().agents.rules_paused, draft, on_event: Rc::new(bind.with(Self::on_rules_event)) };
        render_rules_page(view, &self.theme)
    }

    fn on_rules_event(&mut self, event: RulesEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            RulesEvent::Tab(tab) => self.rules.tab = tab,
            RulesEvent::NewRule => self.new_rule(None, window, cx),
            RulesEvent::FromRecipe(key) => self.rule_from_recipe(key, window, cx),
            RulesEvent::Edit(id) => self.edit_rule(&id, window, cx),
            RulesEvent::Toggle(id) => self.toggle_rule(&id, window, cx),
            RulesEvent::Delete(id) => self.remove_rule(&id, window, cx),
            RulesEvent::Undo(run) => self.undo_rule_run_now(&run, window, cx),
            RulesEvent::OpenPost(id) => {
                self.select_nav(NavigationTab::Timeline, window, cx);
                self.select_post(id, window, cx);
            }
            RulesEvent::TogglePause => self.toggle_rules_pause(window, cx),
            RulesEvent::Draft(event) => self.on_draft_event(event, window, cx),
        }
        cx.notify();
    }
}
