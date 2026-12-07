//! The stream's filters as three short rows of chips beside each other: whose versions (all,
//! mine, the agents, one agent), which bump, and how far back.

use super::{send, VersionsEvent, VersionsView};
use crate::domain::data::history::stream::{DateWindow, WhoFilter};
use crate::domain::data::history::Bump;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Selectable, Sizable};
use gpui_kit::*;

fn chip(id: ElementId, label: String, active: bool, click: impl Fn(&mut Window, &mut App) + 'static) -> Button {
    Button::new(id).ghost().xsmall().selected(active).label(label).on_click(move |_, window, cx| click(window, cx))
}

/// One labelled row of chips.
fn group(label_key: &str, chips: Vec<Button>, theme: &ThemeTokens) -> Div {
    let label = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr(label_key));
    div().flex().flex_col().gap(theme.spacing_3xs).child(label).child(div().flex().flex_wrap().gap(theme.spacing_2xs).children(chips))
}

fn who_chips(view: &VersionsView<'_>) -> Vec<Button> {
    let fixed = [WhoFilter::Everyone, WhoFilter::Mine, WhoFilter::Agents].map(|who| {
        let id = dev_ids::item(dev_ids::VERSIONS_WHO, who.key());
        chip(id, tr(&format!("versions.who.{}", who.key())), view.filter.who == who, send(&view.on_event, VersionsEvent::Who(who.clone())))
    });
    let agents = view.agents.iter().map(|agent| {
        let who = WhoFilter::Agent(agent.id.clone());
        let id = dev_ids::item(dev_ids::VERSIONS_WHO, agent.id.as_str());
        chip(id, agent.name.clone(), view.filter.who == who, send(&view.on_event, VersionsEvent::Who(who.clone())))
    });
    fixed.into_iter().chain(agents).collect()
}

fn bump_chips(view: &VersionsView<'_>) -> Vec<Button> {
    let all = chip(dev_ids::item(dev_ids::VERSIONS_BUMP, "all"), tr("versions.bump.all"), view.filter.bump.is_none(), send(&view.on_event, VersionsEvent::Bump(None)));
    let levels = Bump::ALL.into_iter().rev().map(|bump| {
        let label = tr(crate::ui::features::composer::bump_label_key(bump));
        chip(dev_ids::item(dev_ids::VERSIONS_BUMP, bump.key()), label, view.filter.bump == Some(bump), send(&view.on_event, VersionsEvent::Bump(Some(bump))))
    });
    std::iter::once(all).chain(levels).collect()
}

fn window_chips(view: &VersionsView<'_>) -> Vec<Button> {
    DateWindow::ALL
        .into_iter()
        .map(|window| chip(dev_ids::item(dev_ids::VERSIONS_WINDOW, window.key()), tr(&format!("versions.window.{}", window.key())), view.filter.window == window, send(&view.on_event, VersionsEvent::Window(window))))
        .collect()
}

/// The three rows, side by side where they fit.
pub(super) fn render_filters(view: &VersionsView<'_>, theme: &ThemeTokens) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(theme.section_gap)
        .p(theme.card_padding)
        .rounded(theme.radius_md)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .child(group("versions.filter.who", who_chips(view), theme))
        .child(group("versions.filter.bump", bump_chips(view), theme))
        .child(group("versions.filter.window", window_chips(view), theme))
}
