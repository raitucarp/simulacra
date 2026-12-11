//! Choosing a class: each with its emblem and what it is like; the one that fits the
//! strongest attributes is marked. Changing it costs nothing.

use super::super::events::JourneyAction;
use super::super::panel::JourneyPanel;
use super::super::text::{attribute_name, class_about, class_name, tr};
use crate::domain::journey::{suggested_class, JourneyClass};
use crate::domain::preferences::Choice;
use crate::ui::components::{meta_badge, observed, BadgeColors};
use crate::ui::dev_ids;
use crate::ui::features::journal::render::common::{block_title, caption, surface};
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{Illustration, JourneyArt};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;

impl JourneyPanel {
    pub(super) fn class_card(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let suggested = suggested_class(&self.data.state.attributes);
        let tiles: Vec<AnyElement> = JourneyClass::ALL.iter().map(|class| self.class_tile(*class, *class == suggested, cx)).collect();
        surface(theme)
            .child(block_title(LucideIcon::Shield, theme.accent_dialectic, tr("journey.class.title"), theme))
            .child(caption(tr("journey.class.hint"), theme))
            .child(div().w_full().flex().flex_wrap().gap(theme.control_gap).children(tiles))
    }

    fn class_tile(&self, class: JourneyClass, suggested: bool, cx: &mut Context<Self>) -> AnyElement {
        let theme = &self.theme;
        let [first, second] = class.favours();
        let drawn_to = t!("journey.class.favours", first = attribute_name(first), second = attribute_name(second)).to_string();
        let head = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(theme.inline_gap)
            .child(div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(class_name(class)))
            .when(suggested, |row| row.child(meta_badge(&tr("journey.class.suggested"), BadgeColors::new(theme.accent_success_text, theme.accent_success_subtle, theme.accent_success_border), theme)));
        let words = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(head).child(caption(class_about(class), theme)).child(caption(drawn_to, theme));
        let (chosen, hover) = (self.data.class == class, theme.hover_bg);
        let tile = div()
            .id(dev_ids::item(dev_ids::JOURNEY_CLASS, class.key()))
            .flex_1()
            .min_w(theme.journey_card_min_width)
            .flex()
            .items_center()
            .gap(theme.stack_gap)
            .p(theme.card_padding)
            .rounded(theme.radius_md)
            .border(theme.border_width_hairline)
            .cursor_pointer()
            .when(chosen, |tile| tile.bg(theme.accent_brand_subtle).border_color(theme.accent_brand))
            .when(!chosen, |tile| tile.border_color(theme.border_subtle).hover(move |style| style.bg(hover)))
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(JourneyAction::ChooseClass(class))))
            .child(Illustration::journey(JourneyArt::Emblem(class)).width(theme.journey_emblem_size))
            .child(words);
        observed(tile).into_any_element()
    }
}
