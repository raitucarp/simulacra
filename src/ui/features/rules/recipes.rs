//! "Recipes": ready-made rules, each with its picture, its name and what it does. Using one
//! opens the editor with it filled in, so its words can be changed before saving.

use super::{send, RulesEvent, RulesView};
use crate::domain::rules::RecipeKey;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::guides::{coach_mark, CoachMark};
use crate::ui::illustration::{Illustration, RecipeArt};
use crate::ui::motion::MotionExt;
use gpui_kit::component::button::Button;
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;

/// One recipe as the gallery shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeCard {
    pub key: RecipeKey,
    pub name: String,
    pub sentence: String,
}

/// The picture of a recipe.
pub fn recipe_art(key: RecipeKey) -> RecipeArt {
    match key {
        RecipeKey::AnsweredDone => RecipeArt::AnsweredDone,
        RecipeKey::DraftsShelf => RecipeArt::DraftsShelf,
        RecipeKey::QuietNudge => RecipeArt::QuietNudge,
        RecipeKey::EvergreenSeries => RecipeArt::EvergreenSeries,
        RecipeKey::AskOnQuestion => RecipeArt::AskOnQuestion,
        RecipeKey::QuotedNotify => RecipeArt::QuotedNotify,
        RecipeKey::WeeklyReview => RecipeArt::WeeklyReview,
        RecipeKey::TempArchive => RecipeArt::TempArchive,
    }
}

fn recipe_card(card: &RecipeCard, view: &RulesView<'_>, theme: &ThemeTokens) -> impl IntoElement {
    let art = recipe_art(card.key);
    let picture = Illustration::asset(art.path(), RecipeArt::KIND).width(theme.rule_recipe_art_width);
    let name = div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(card.name.clone());
    let sentence = div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(card.sentence.clone());
    let pick = send(&view.on_event, RulesEvent::FromRecipe(card.key));
    let using = Button::new(SharedString::from(format!("rule-recipe-use-{}", card.key.key()))).outline().small().label(t!("rules.use_recipe").to_string()).on_click(move |_, window, cx| pick(window, cx));
    let text = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(name).child(sentence).child(div().flex().pt(theme.spacing_xs).child(using));
    div()
        .dev_id(dev_ids::item(dev_ids::RULE_RECIPE, card.key.key()))
        .w_full()
        .p(theme.card_padding)
        .rounded(theme.radius_md)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .flex()
        .items_center()
        .gap(theme.control_gap)
        .child(div().flex_none().child(picture))
        .child(text)
}

/// Every recipe, one card each.
pub(super) fn render_recipes(view: &RulesView<'_>, theme: &ThemeTokens) -> Div {
    let hint = div().flex().items_center().gap(theme.control_gap).child(div().flex_1().text_size(theme.font_size_sm).text_color(theme.text_muted).child(t!("rules.recipes_hint").to_string())).children(coach_mark(CoachMark::RuleRecipes, theme));
    let cards = view.recipes.iter().enumerate().map(|(n, card)| div().w_full().child(recipe_card(card, view, theme)).stagger_in(SharedString::from(format!("rule-recipe-enter-{}", card.key.key())), n, theme));
    div().flex().flex_col().gap(theme.stack_gap).child(hint).children(cards)
}
