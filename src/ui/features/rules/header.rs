//! The top of the Rules screen: its title and count, Pause and New rule, and the tabs.

use super::{send, RulesEvent, RulesTab, RulesView};
use crate::theme::ThemeTokens;
use crate::ui::components::{hero_band, observed};
use crate::ui::components::segmented::{segment_pill, segmented_track, Segment};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;

pub(super) fn tab_bar(view: &RulesView<'_>, theme: &ThemeTokens) -> Div {
    let pills = RulesTab::ALL.map(|tab| {
        let label = crate::ui::features::data::tr(&format!("rules.tab.{}", tab.key()));
        let segment = Segment {
            id: dev_ids::item(dev_ids::RULES_TAB, tab.key()),
            icon: match tab {
                RulesTab::Mine => LucideIcon::Zap,
                RulesTab::Recipes => LucideIcon::Sparkles,
                RulesTab::History => LucideIcon::RotateCcwClock,
            },
            label: label.clone(),
            active: view.tab == tab,
            active_icon_color: theme.accent_brand,
        };
        observed(segment_pill(segment, theme, send(&view.on_event, RulesEvent::Tab(tab))).role(Role::Tab).aria_selected(view.tab == tab).aria_label(label))
    });
    segmented_track(theme).children(pills)
}

pub(super) fn header(view: &RulesView<'_>, theme: &ThemeTokens) -> Div {
    let title = div().text_size(theme.font_size_xl).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("rules.title").to_string());
    let count = div().text_size(theme.font_size_sm).text_color(theme.text_muted).child(crate::i18n::t_count("rules.count", view.rules.len()));
    let pause_key = if view.paused { "rules.resume" } else { "rules.pause" };
    let pause = Button::new(dev_ids::RULES_PAUSE).outline().small().label(t!(pause_key).to_string()).on_click({
        let send = send(&view.on_event, RulesEvent::TogglePause);
        move |_, window, cx| send(window, cx)
    });
    let new = Button::new(dev_ids::RULES_NEW).primary().small().label(t!("rules.new").to_string()).on_click({
        let send = send(&view.on_event, RulesEvent::NewRule);
        move |_, window, cx| send(window, cx)
    });
    let titles = div().flex().items_baseline().gap(theme.control_gap).child(title).child(count);
    let actions = div().ml_auto().flex().items_center().gap(theme.control_gap).child(pause).child(new);
    hero_band(theme).flex().items_center().gap(theme.control_gap).child(titles).child(actions)
}
