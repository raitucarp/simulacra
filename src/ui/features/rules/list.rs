//! "My rules": each rule as its sentence, with a switch, when it last ran and how often (a
//! click shows its own runs under it), and a menu to edit, quote, file or delete it.

use crate::ui::components::NamedButton;
use super::{send, RulesAction, RulesEvent, RulesView, RunRow};
use crate::domain::document::CollectionId;
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::{art_note, art_state, meta_badge, observed, ArtState, BadgeColors};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, Illustration, SpotKey};
use crate::ui::menus::render_menu;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::Sizable;
use gpui_kit::component::menu::ContextMenuExt;
use gpui_kit::component::switch::Switch;
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;

/// One rule as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleRow {
    pub id: PostId,
    pub sentence: String,
    pub enabled: bool,
    pub last_ran: Option<Timestamp>,
    pub runs: usize,
    /// The first line of the post the rule watches, for a rule on one post.
    pub watched: Option<String>,
    /// Its runs show under it (opened from its run count, a search, a quote or a collection).
    pub shown: bool,
    /// Its latest runs, newest first, while they show.
    pub own_runs: Vec<RunRow>,
    /// The collections it is filed in.
    pub filed: Vec<CollectionId>,
    /// It asks an agent, so its runs call your AI provider and count against today's budget.
    pub ai: bool,
}

fn status_line(row: &RuleRow) -> String {
    let runs = crate::i18n::t_count("rules.runs", row.runs);
    match row.last_ran {
        Some(at) => t!("rules.last_ran", when = crate::ui::format::date_time(at), runs = runs).to_string(),
        None => t!("rules.never_ran").to_string(),
    }
}

fn rule_card(row: &RuleRow, collections: &[(CollectionId, String)], on_event: &RulesAction, theme: &ThemeTokens) -> impl IntoElement {
    let id = dev_ids::item(dev_ids::RULE_CARD, row.id.as_str());
    let toggle = send(on_event, RulesEvent::Toggle(row.id.clone()));
    let switch = Switch::new(SharedString::from(format!("rule-switch-{}", row.id))).checked(row.enabled).small().accessibility_label(t!("a11y.rule_on").to_string()).on_click(move |_, window, cx| toggle(window, cx));
    let tone = if row.enabled { theme.text_primary } else { theme.text_muted };
    let sentence = div().flex_1().min_w_0().text_size(theme.font_size_sm).text_color(tone).child(row.sentence.clone());
    let watched = row.watched.as_ref().map(|first| div().text_size(theme.font_size_xs).text_color(theme.text_muted).truncate().child(t!("rules.on_post", post = first).to_string()));
    let status = super::rule_runs::runs_toggle(row, status_line(row), on_event, theme);
    let edit = send(on_event, RulesEvent::Edit(row.id.clone()));
    let edit = Button::new(SharedString::from(format!("rule-edit-{}", row.id))).ghost().small().icon(LucideIcon::Pencil.icon()).named(t!("a11y.edit").to_string()).on_click(move |_, window, cx| edit(window, cx));
    let ai = row.ai.then(|| meta_badge(&t!("rules.ai_badge"), BadgeColors::new(theme.accent_brand_text, theme.accent_brand_subtle, theme.accent_brand_border), theme).flex_none()); // P12
    let top = div().flex().items_start().gap(theme.control_gap).child(div().pt(theme.spacing_3xs).child(gpui_kit::component::Icon::new(LucideIcon::Zap).size(theme.icon_size_sm).text_color(theme.accent_brand_text))).child(sentence).children(ai).child(edit).child(switch);
    let body = div().flex().flex_col().gap(theme.spacing_3xs).child(top).children(watched).child(status).children(super::rule_runs::render_rule_runs(row, on_event, theme));
    let menu = super::rule_menu::rule_menu(row, collections, on_event);
    let edge = if row.shown { theme.accent_brand } else { theme.border_subtle };
    let card = div().id(id).w_full().p(theme.card_padding).rounded(theme.radius_md).bg(theme.bg_card).border(theme.border_width_hairline).border_color(edge).child(body);
    observed(card).context_menu(move |popup, window, cx| render_menu(popup, &menu, window, cx))
}

/// The note shown while every rule is paused.
pub(super) fn paused_note(theme: &ThemeTokens) -> Div {
    art_note(Illustration::spot(SpotKey::Calm), t!("rules.paused_note").to_string(), theme)
}

/// The user's rules, or a picture saying there are none yet.
pub(super) fn render_list(view: &RulesView<'_>, theme: &ThemeTokens) -> Div {
    if view.rules.is_empty() {
        let new = crate::ui::components::ArtAction::command(crate::ui::dev_ids::RULES_EMPTY_NEW, crate::ui::icons::LucideIcon::Plus, t!("palette.cmd.new_rule"), crate::ui::features::command_palette::CommandId::NewRule); // P18
        let empty = ArtState::titled(Illustration::empty(EmptyKey::NoRules), t!("rules.empty.title").to_string(), t!("rules.empty.hint").to_string()).action(new);
        return art_state(empty, theme).child(crate::ui::features::docs::learn_more(crate::docs::LearnTopic::Rules, theme)).py(theme.section_gap);
    }
    div().flex().flex_col().gap(theme.stack_gap).children(view.rules.iter().map(|row| rule_card(row, &view.collections, &view.on_event, theme)))
}
