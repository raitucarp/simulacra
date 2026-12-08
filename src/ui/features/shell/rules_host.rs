//! The Rules screen in the shell (if-then posts): the rule being written, the rule whose runs
//! show, and the screen's events: switch, edit, delete, undo a run, quote or file a rule, open its version history,
//! pause every rule.

use super::binder::Binder;
use super::rules_draft::RuleDraft;
use super::view::AppView;
use crate::domain::data::saved::ItemRef;
use crate::domain::PostId;
use crate::domain::ProfileId;
use crate::state::NavigationTab;
use crate::ui::features::data::{DataEvent, VersionsMenuEvent};
use crate::ui::features::rules::sentence::{names_of, sentence};
use crate::ui::features::rules::{render_rules_page, DraftView, RulesEvent, RulesTab, RulesView};
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;
use std::rc::Rc;

/// What the Rules screen keeps for the session.
#[derive(Default)]
pub struct RulesHost {
    pub tab: RulesTab,
    pub draft: Option<RuleDraft>,
    /// The rule whose own runs show under it.
    pub shown: Option<PostId>,
}

impl AppView {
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
        let on_event = Rc::new(bind.with(Self::on_rules_event));
        let view = RulesView { tab: self.rules.tab, rules: self.rule_rows(), recipes: self.recipe_cards(), runs: self.run_rows(), collections: self.network_collections(), paused: self.state.preferences().agents.rules_paused, draft, on_event };
        render_rules_page(view, &self.theme)
    }

    /// Opens rule `id` on the Rules screen with its runs under it (from a search, a quote or
    /// a collection).
    pub(crate) fn show_rule(&mut self, id: PostId, window: &mut Window, cx: &mut Context<Self>) {
        (self.rules.tab, self.rules.draft, self.rules.shown) = (RulesTab::Mine, None, Some(id));
        if self.state.active_tab != NavigationTab::Rules {
            self.select_nav(NavigationTab::Rules, window, cx);
        }
        cx.notify();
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
            RulesEvent::ShowRuns(id) => self.rules.shown = (self.rules.shown.as_ref() != Some(&id)).then_some(id),
            RulesEvent::Quote(id) => self.quote_post(id, window, cx),
            RulesEvent::History(id) => self.on_versions_menu(VersionsMenuEvent::Timeline(id), window, cx),
            RulesEvent::File(id, collection) => self.file_post(&id, &collection, window, cx),
            RulesEvent::Unfile(id, collection) => self.remove_entry(&collection, ItemRef::Post(id), cx),
            RulesEvent::NewCollectionFor(id) => self.on_post_data_event(DataEvent::NewCollectionFor(id), window, cx),
            RulesEvent::TogglePause => self.toggle_rules_pause(window, cx),
            RulesEvent::Draft(event) => self.on_draft_event(event, window, cx),
        }
        cx.notify();
    }
}
