//! The Rules screen (if-then posts): the user's rules with a switch each, recipes to start
//! from, and every run with its Undo. A rule is written as a sentence of chips: when
//! something happens to which posts, if what holds, then what to do.

pub mod choices;
mod editor;
mod editor_rows;
mod header;
mod history;
pub mod labels;
mod list;
mod menus;
mod recipes;
mod rule_menu;
mod rule_runs;
pub mod sentence;
mod then_choices;
pub mod values;
#[cfg(test)]
mod tests;

pub use editor::DraftView;
pub use history::RunRow;
pub use list::RuleRow;
pub use recipes::RecipeCard;

use crate::domain::rules::{Condition, RecipeKey, RuleAction, Trigger};
use crate::domain::document::CollectionId;
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use gpui_kit::*;
use std::rc::Rc;

/// The three tabs of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RulesTab {
    #[default]
    Mine,
    Recipes,
    History,
}

impl RulesTab {
    pub const ALL: [Self; 3] = [Self::Mine, Self::Recipes, Self::History];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Mine => "mine",
            Self::Recipes => "recipes",
            Self::History => "history",
        }
    }
}

/// A change to the rule being written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftEvent {
    When(Trigger),
    AddCondition(Condition),
    Condition(usize, Condition),
    RemoveCondition(usize),
    AddAction(RuleAction),
    Action(usize, RuleAction),
    RemoveAction(usize),
    Try,
    Save,
    Cancel,
}

/// Everything the Rules screen asks the shell to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RulesEvent {
    Tab(RulesTab),
    NewRule,
    FromRecipe(RecipeKey),
    Edit(PostId),
    Toggle(PostId),
    Delete(PostId),
    Undo(String),
    OpenPost(PostId),
    /// Shows or folds a rule's own runs under it.
    ShowRuns(PostId),
    Quote(PostId),
    /// Opens the rule's version timeline in the Versions place.
    History(PostId),
    File(PostId, CollectionId),
    Unfile(PostId, CollectionId),
    NewCollectionFor(PostId),
    TogglePause,
    Draft(DraftEvent),
}

pub type RulesAction = Rc<dyn Fn(RulesEvent, &mut Window, &mut App) + 'static>;

/// A click that sends `event`.
pub(crate) fn send(on_event: &RulesAction, event: RulesEvent) -> impl Fn(&mut Window, &mut App) + 'static {
    let on_event = on_event.clone();
    move |window, cx| on_event(event.clone(), window, cx)
}

/// What the screen shows.
pub struct RulesView<'a> {
    pub tab: RulesTab,
    pub rules: Vec<RuleRow>,
    pub recipes: Vec<RecipeCard>,
    pub runs: Vec<RunRow>,
    /// The active network's collections, a rule can be filed in.
    pub collections: Vec<(CollectionId, String)>,
    pub paused: bool,
    /// The rule being written, shown in place of the tabs.
    pub draft: Option<DraftView<'a>>,
    pub on_event: RulesAction,
}

/// The screen: a header, then the editor while a rule is being written, else the tabs.
pub fn render_rules_page(view: RulesView<'_>, theme: &ThemeTokens) -> AnyElement {
    let mut column = div().w_full().max_w(theme.tasks_page_max_width).flex().flex_col().gap(theme.section_gap).child(header::header(&view, theme));
    column = column.children(view.paused.then(|| list::paused_note(theme)));
    column = match &view.draft {
        Some(draft) => column.child(editor::render_editor(draft, &view.on_event, theme)),
        None => column.child(header::tab_bar(&view, theme)).child(match view.tab {
            RulesTab::Mine => list::render_list(&view, theme),
            RulesTab::Recipes => recipes::render_recipes(&view, theme),
            RulesTab::History => history::render_history(&view, theme),
        }),
    };
    div().dev_id(dev_ids::RULES).size_full().overflow_y_scroll().bg(theme.bg_app).flex().justify_center().items_start().px(theme.panel_padding).py(theme.panel_padding).child(column).into_any_element()
}
