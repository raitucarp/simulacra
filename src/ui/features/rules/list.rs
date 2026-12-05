//! "My rules": each rule as its sentence, with a switch, when it last ran and how often, and
//! a menu to edit, open or delete it.

use super::{send, RulesAction, RulesEvent, RulesView};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::{art_note, art_state, observed, ArtState};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, Illustration, SpotKey};
use crate::ui::menus::{render_menu, MenuItem, MenuSection, MenuSpec, MenuText};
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
}

fn rule_menu(row: &RuleRow, on_event: &RulesAction) -> MenuSpec {
    let edit = MenuItem::new("rule.edit", MenuText::key("rules.edit")).icon(LucideIcon::Pencil).on_click(send(on_event, RulesEvent::Edit(row.id.clone())));
    let open = MenuItem::new("rule.open", MenuText::key("rules.open_post")).icon(LucideIcon::ExternalLink).on_click(send(on_event, RulesEvent::OpenPost(row.id.clone())));
    let delete = MenuItem::new("rule.delete", MenuText::key("rules.delete")).icon(LucideIcon::Trash).destructive().on_click(send(on_event, RulesEvent::Delete(row.id.clone())));
    MenuSpec::new().section(MenuSection::new().entry(edit).entry(open)).section(MenuSection::new().entry(delete))
}

fn status_line(row: &RuleRow) -> String {
    let runs = crate::i18n::t_count("rules.runs", row.runs);
    match row.last_ran {
        Some(at) => t!("rules.last_ran", when = crate::ui::format::date_time(at), runs = runs).to_string(),
        None => t!("rules.never_ran").to_string(),
    }
}

fn rule_card(row: &RuleRow, on_event: &RulesAction, theme: &ThemeTokens) -> impl IntoElement {
    let id = dev_ids::item(dev_ids::RULE_CARD, row.id.as_str());
    let toggle = send(on_event, RulesEvent::Toggle(row.id.clone()));
    let switch = Switch::new(SharedString::from(format!("rule-switch-{}", row.id))).checked(row.enabled).small().on_click(move |_, window, cx| toggle(window, cx));
    let tone = if row.enabled { theme.text_primary } else { theme.text_muted };
    let sentence = div().flex_1().min_w_0().text_size(theme.font_size_sm).text_color(tone).child(row.sentence.clone());
    let watched = row.watched.as_ref().map(|first| div().text_size(theme.font_size_xs).text_color(theme.text_muted).truncate().child(t!("rules.on_post", post = first).to_string()));
    let status = div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(status_line(row));
    let edit = send(on_event, RulesEvent::Edit(row.id.clone()));
    let edit = Button::new(SharedString::from(format!("rule-edit-{}", row.id))).ghost().small().icon(LucideIcon::Pencil.icon()).on_click(move |_, window, cx| edit(window, cx));
    let top = div().flex().items_start().gap(theme.control_gap).child(div().pt(theme.spacing_3xs).child(gpui_kit::component::Icon::new(LucideIcon::Zap).size(theme.icon_size_sm).text_color(theme.accent_brand))).child(sentence).child(edit).child(switch);
    let body = div().flex().flex_col().gap(theme.spacing_3xs).child(top).children(watched).child(status);
    let menu = rule_menu(row, on_event);
    let card = div().id(id).w_full().p(theme.card_padding).rounded(theme.radius_md).bg(theme.bg_card).border(theme.border_width_hairline).border_color(theme.border_subtle).child(body);
    observed(card).context_menu(move |popup, window, cx| render_menu(popup, &menu, window, cx))
}

/// The note shown while every rule is paused.
pub(super) fn paused_note(theme: &ThemeTokens) -> Div {
    art_note(Illustration::spot(SpotKey::Calm), t!("rules.paused_note").to_string(), theme)
}

/// The user's rules, or a picture saying there are none yet.
pub(super) fn render_list(view: &RulesView<'_>, theme: &ThemeTokens) -> Div {
    if view.rules.is_empty() {
        let empty = ArtState::titled(Illustration::empty(EmptyKey::NoRules), t!("rules.empty.title").to_string(), t!("rules.empty.hint").to_string());
        return art_state(empty, theme).child(crate::ui::features::docs::learn_more(crate::docs::LearnTopic::Rules, theme)).py(theme.section_gap);
    }
    div().flex().flex_col().gap(theme.stack_gap).children(view.rules.iter().map(|row| rule_card(row, &view.on_event, theme)))
}
