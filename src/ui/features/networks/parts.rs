//! Pieces the panes share: the pick of the network content goes to, a ticked row, a card.

use super::list::NetworkRow;
use super::{tr, NetworksEvent};
use crate::domain::NetworkId;
use crate::theme::ThemeTokens;
use crate::ui::components::{chip_row, choice_chip, Activate, KeyboardStop};
use crate::ui::dev_ids;
use crate::ui::features::data::{sheet_heading, DataAction, DataEvent};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::*;
use std::rc::Rc;

/// "Move it to": a chip per other network, `picked` on.
pub(super) fn target_pick(rows: &[NetworkRow], from: &NetworkId, picked: Option<&NetworkId>, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let chips = rows.iter().filter(|row| &row.id != from).map(|row| {
        let on_event = on_event.clone();
        let event = DataEvent::Networks(NetworksEvent::Target(row.id.clone()));
        let id = SharedString::from(format!("{}-{}", dev_ids::NETWORKS_TARGET, row.id));
        choice_chip(id, &row.name, picked == Some(&row.id), theme, move |window, cx| on_event(event.clone(), window, cx))
    });
    div().flex().flex_col().gap(theme.stack_gap).child(sheet_heading(tr("networks.move_to"), theme)).child(chip_row(theme).children(chips))
}

/// A clickable row with a checkbox, its label and a muted detail.
pub(super) fn check_row(id: SharedString, label: String, detail: Option<String>, checked: bool, event: NetworksEvent, on_event: &DataAction, theme: &ThemeTokens) -> Stateful<Div> {
    let on_event = on_event.clone();
    let press: Activate = Rc::new(move |window, cx| on_event(DataEvent::Networks(event.clone()), window, cx));
    let text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(div().text_size(theme.font_size_xs).text_color(theme.text_primary).truncate().child(label.clone()))
        .children(detail.map(|detail| div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(detail)));
    div()
        .id(id.clone())
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .px(theme.spacing_xs)
        .py(theme.spacing_3xs)
        .rounded(theme.radius_sm)
        .cursor_pointer()
        .hover(|style| style.bg(theme.hover_bg))
        .pressable(theme, label, press)
        .child(Checkbox::new(SharedString::from(format!("{id}-box"))).checked(checked))
        .child(text)
}

/// A bordered card.
pub(super) fn card(theme: &ThemeTokens) -> Div {
    div().flex().flex_col().gap(theme.spacing_xs).p(theme.spacing_sm).rounded(theme.radius_md).border(theme.border_width_hairline).border_color(theme.border_subtle)
}

/// A labelled section.
pub(super) fn section(title: String, theme: &ThemeTokens) -> Div {
    div().flex().flex_col().gap(theme.stack_gap).child(sheet_heading(title, theme))
}
