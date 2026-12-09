//! The `rules` set: the demo with six rules (four recipes, one of them off, one watching a post,
//! and one a like sets off, for the notice) and a few runs, for the pictures of the Rules guide.

use super::failed;
use crate::domain::rules::{Happening, RecipeKey, RuleAction, RuleCause, RuleLimits, RuleScope, RuleSpec, Trigger};
use crate::domain::PostId;
use crate::error::Result;
use crate::state::AppState;
use crate::ui::features::rules::sentence::{names_of, sentence};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};

/// The post the watching rule waits on.
pub const WATCHED: &str = "demo_p36";

/// The user's question the answered recipe ran on.
const QUESTION: &str = "demo_p18";

/// The recipes saved, oldest first; the last one is turned off.
const RECIPES: [RecipeKey; 4] = [RecipeKey::AnsweredDone, RecipeKey::DraftsShelf, RecipeKey::QuotedNotify, RecipeKey::TempArchive];

/// The runs: the recipe, the post and how long ago, in minutes.
const RUNS: [(RecipeKey, &str, i64); 3] = [(RecipeKey::DraftsShelf, "demo_x07", 2 * 24 * 60), (RecipeKey::AnsweredDone, QUESTION, 5 * 60), (RecipeKey::QuotedNotify, "demo_p30", 40)];

pub(super) fn add(state: &mut AppState, now: Timestamp) -> Result<()> {
    state.set_question(&PostId::from(QUESTION), true)?;
    let written = now - (3 * 24).hours();
    let mut ids = Vec::new();
    for key in RECIPES {
        ids.push((key, crate::time::with_now(written, || save(state, recipe(key, written)))?));
    }
    let mut nudge = recipe(RecipeKey::QuietNudge, written);
    nudge.scope = RuleScope::Watch(PostId::from(WATCHED));
    crate::time::with_now(written, || save(state, nudge))?;
    crate::time::with_now(written, || save(state, liked()))?;
    let id = |key: RecipeKey| ids.iter().find(|(saved, _)| *saved == key).map(|(_, id)| id.clone()).ok_or_else(|| failed(format!("no {} rule", key.key())));
    for (key, post, minutes) in RUNS {
        let (rule, at) = (id(key)?, now - minutes.minutes());
        let cause = RuleCause { rule: rule.clone(), depth: 1 };
        crate::time::with_now(at, || state.run_rule(&rule, Some(&PostId::from(post)), happening(key), cause, at)).ok_or_else(|| failed(format!("the {} rule did not run", key.key())))?;
    }
    state.set_rule_enabled(&id(RecipeKey::TempArchive)?, false)
}

/// `key` in English words.
fn recipe(key: RecipeKey, now: Timestamp) -> RuleSpec {
    let words = |word: &str| crate::ui::features::data::tr(&format!("rules.recipe.{}.{word}", key.key()));
    key.spec(&words, now, &TimeZone::system())
}

/// "When a post is liked, add the tag #favorite", which a click in the capture sets off; its notice offers Undo.
fn liked() -> RuleSpec {
    let then = vec![RuleAction::AddTag { tag: "favorite".into() }];
    RuleSpec { scope: RuleScope::Matching, when: Trigger::Liked, conditions: Vec::new(), then, enabled: true, limits: RuleLimits::default(), recipe: None }
}

/// Saves `spec` as a rule post, its sentence as the text.
fn save(state: &mut AppState, spec: RuleSpec) -> Result<PostId> {
    let text = sentence(&names_of(state), &spec);
    state.save_rule(spec, &text)
}

/// What sets off each recipe's run.
fn happening(key: RecipeKey) -> Happening {
    match key {
        RecipeKey::DraftsShelf => Happening::Tagged("draft".into()),
        RecipeKey::QuotedNotify => Happening::Quoted,
        _ => Happening::Replied,
    }
}
