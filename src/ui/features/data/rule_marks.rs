//! The card's rule marks (if-then posts): ⚡ on a post a rule watches, with a hover card
//! listing the rules (a click on one opens it in the editor); "by rule" on a post a rule
//! wrote, opening that rule.

use super::events::{DataAction, DataEvent};
use super::post_menu::DataControls;
use super::post_facts::WatchingRule;
use super::text::tr;
use crate::domain::post::Post;
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{Illustration, SpotKey};
use gpui_kit::component::hover_card::HoverCard;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::Icon;
use gpui_kit::*;

const WATCHED_ID_PREFIX: &str = "post-rule-watched-";
const BY_RULE_ID_PREFIX: &str = "post-by-rule-";
const CARD_RULE_ID_PREFIX: &str = "post-rule-card-";

/// A click on it opens `rule` (for the post `post`).
fn opens(element: Stateful<Div>, on_event: &DataAction, post: &PostId, rule: &PostId, hover: Rgba) -> Stateful<Div> {
    let (on_event, post, rule) = (on_event.clone(), post.clone(), rule.clone());
    element.flex_none().flex().items_center().cursor_pointer().hover(move |style| style.text_color(hover)).on_click(move |_, window, cx| on_event(DataEvent::Rule(post.clone(), Some(rule.clone())), window, cx))
}

/// One rule in the card: ⚡ and its sentence, muted while it is paused.
fn rule_line(rule: &WatchingRule, on_event: &DataAction, post: &PostId, theme: &ThemeTokens) -> Stateful<Div> {
    let tone = if rule.enabled { theme.text_primary } else { theme.text_muted };
    let icon = Icon::new(LucideIcon::Zap).size(theme.icon_size_xs).text_color(if rule.enabled { theme.accent_brand_text } else { theme.text_muted });
    let words = div().flex_1().min_w_0().text_size(theme.font_size_sm).text_color(tone).line_clamp(2).child(rule.words.clone());
    let line = div().id(SharedString::from(format!("{CARD_RULE_ID_PREFIX}{post}-{}", rule.id))).w_full().gap(theme.spacing_xs).px(theme.spacing_xs).py(theme.spacing_2xs).rounded(theme.radius_sm);
    let hover_bg = theme.hover_bg;
    opens(line, on_event, post, &rule.id, theme.text_primary).items_start().hover(move |style| style.bg(hover_bg)).child(div().pt(theme.spacing_3xs).child(icon)).child(words)
}

/// The card shown while the pointer rests on ⚡: a small picture, what it is, and each rule.
fn watched_card(rules: &[WatchingRule], on_event: &DataAction, post: &PostId, theme: &ThemeTokens) -> impl IntoElement {
    let art = Illustration::spot(SpotKey::RuleRan).width(theme.art_compact_width);
    let title = div().flex_1().min_w_0().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(tr("rules.mark.watched"));
    let head = div().flex().items_center().gap(theme.spacing_sm).child(art).child(title);
    let lines = rules.iter().map(|rule| rule_line(rule, on_event, post, theme));
    div().dev_id(dev_ids::item(dev_ids::RULE_MARK_CARD, post.as_str())).w(theme.profile_card_width).max_w_full().p(theme.card_padding).flex().flex_col().gap(theme.spacing_xs).child(head).children(lines)
}

/// ⚡, opening the first rule on a click and showing every rule on hover.
fn watched_mark(post: &Post, controls: &DataControls, theme: &ThemeTokens) -> Option<AnyElement> {
    let first = controls.facts.rules.first()?;
    let key = SharedString::from(format!("{WATCHED_ID_PREFIX}{}", post.id));
    let icon = Icon::new(LucideIcon::Zap).size(theme.icon_size_xs).text_color(theme.accent_brand_text);
    let trigger = opens(div().id(key.clone()), &controls.on_event, &post.id, &first.id, theme.text_secondary).child(icon);
    let (rules, on_event, id, theme) = (controls.facts.rules.clone(), controls.on_event.clone(), post.id.clone(), theme.clone());
    Some(HoverCard::new(key).anchor(Anchor::TopLeft).trigger(trigger).content(move |_, _, _| watched_card(&rules, &on_event, &id, &theme)).into_any_element())
}

/// ⚡ while a rule watches the post, then "by rule" when a rule wrote it.
pub fn render_rule_marks(post: &Post, controls: &DataControls, theme: &ThemeTokens) -> Option<AnyElement> {
    let watched = watched_mark(post, controls, theme);
    let by_rule = post.extras.by_rule.as_ref().map(|rule| {
        let tip = tr("rules.mark.by_rule_tooltip");
        let text = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr("rules.mark.by_rule"));
        let mark = div().id(SharedString::from(format!("{BY_RULE_ID_PREFIX}{}", post.id))).tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx));
        opens(mark, &controls.on_event, &post.id, rule, theme.text_secondary).child(text)
    });
    if watched.is_none() && by_rule.is_none() {
        return None;
    }
    Some(div().flex_none().flex().items_center().gap(theme.spacing_xs).children(watched).children(by_rule).into_any_element())
}
