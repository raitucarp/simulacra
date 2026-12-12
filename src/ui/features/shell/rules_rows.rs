//! What the Rules screen lists (if-then posts): each rule with its own runs while they show,
//! the recipes, and every run for the History tab.

use super::view::AppView;
use crate::domain::data::saved::ItemRef;
use crate::domain::document::CollectionId;
use crate::domain::rules::{title_of, RecipeKey, RuleRun, RuleSpec};
use crate::domain::{Post, PostId};
use crate::ui::features::rules::sentence::{action, names_of, sentence};
use crate::ui::features::rules::{RecipeCard, RuleRow, RunRow};
use jiff::Timestamp;
use rust_i18n::t;

/// Most runs the History tab lists.
const HISTORY_LIMIT: usize = 200;
/// Most runs shown under one rule.
const OWN_RUNS_LIMIT: usize = 20;

impl AppView {
    pub(super) fn first_line(&self, post: &PostId) -> Option<String> {
        self.state.get_post(post).map(|post| title_of(&post.content))
    }

    /// The collections rule `id` is filed in.
    fn filed_in(&self, id: &PostId) -> Vec<CollectionId> {
        let item = ItemRef::Post(id.clone());
        self.data.shelf.entries.iter().filter(|entry| entry.item == item).map(|entry| entry.collection.clone()).collect()
    }

    fn rule_row(&self, post: &Post, spec: &RuleSpec) -> RuleRow {
        let (names, log) = (names_of(&self.state), self.state.rules.log());
        let watched = match &spec.scope {
            crate::domain::rules::RuleScope::Watch(watched) => self.first_line(watched),
            crate::domain::rules::RuleScope::Matching => None,
        };
        let shown = self.rules.shown.as_ref() == Some(&post.id);
        let own_runs = if shown { log.of_rule(&post.id).take(OWN_RUNS_LIMIT).map(|run| self.run_row(run)).collect() } else { Vec::new() };
        RuleRow { id: post.id.clone(), sentence: sentence(&names, spec), enabled: spec.enabled, last_ran: log.last_run(&post.id), runs: log.of_rule(&post.id).count(), watched, shown, own_runs, filed: self.filed_in(&post.id), ai: spec.then.iter().any(|action| matches!(action, crate::domain::rules::RuleAction::AskAgent { .. })) }
    }

    pub(super) fn rule_rows(&self) -> Vec<RuleRow> {
        self.state.rules.rules().map(|(post, spec)| self.rule_row(post, spec)).collect()
    }

    pub(super) fn recipe_cards(&self) -> Vec<RecipeCard> {
        let (names, now, tz) = (names_of(&self.state), Timestamp::now(), jiff::tz::TimeZone::system());
        let card = |key: &RecipeKey| {
            let words = |word: &str| crate::ui::features::data::tr(&format!("rules.recipe.{}.{word}", key.key()));
            RecipeCard { key: *key, name: crate::ui::features::data::tr(&format!("rules.recipe.{}.name", key.key())), sentence: sentence(&names, &key.spec(&words, now, &tz)) }
        };
        RecipeKey::ALL.iter().map(card).collect()
    }

    fn run_row(&self, run: &RuleRun) -> RunRow {
        let names = names_of(&self.state);
        let rule = self.state.rules.get(&run.rule).and_then(|post| post.kind.rule().map(|spec| sentence(&names, spec))).unwrap_or_else(|| t!("rules.deleted_rule").to_string());
        RunRow {
            id: run.id.clone(),
            at: run.at,
            rule,
            post: run.post.as_ref().and_then(|post| self.first_line(post).map(|first| (post.clone(), first))),
            done: run.done.iter().map(|a| action(&names, a)).collect(),
            skipped: run.skipped.len(),
            can_undo: run.can_undo(),
            undone: run.undone,
        }
    }

    pub(super) fn run_rows(&self) -> Vec<RunRow> {
        self.state.rules.log().all().iter().rev().take(HISTORY_LIMIT).map(|run| self.run_row(run)).collect()
    }
}
