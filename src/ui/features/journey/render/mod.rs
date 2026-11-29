//! The Journey screen: a header (art, title, privacy note) with its tabs above the current
//! tab, in a centred column.

mod attributes;
mod cabinet;
mod character;
mod classes;
mod forest;
mod header;
mod level;
mod mini;
mod node_card;
mod pomodoro;
mod quest_map;
mod quests;
mod small_quests;

pub(super) use small_quests::small_quest_row;

use super::panel::JourneyPanel;
use super::tab::JourneyTab;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::responsive::LayoutClass;
use gpui_kit::*;

const SCROLL_ID: &str = "journey-scroll";

impl Render for JourneyPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.clone();
        let class = LayoutClass::of_window(window, &theme);
        let column = div()
            .w_full()
            .max_w(theme.journey_page_max_width)
            .flex()
            .flex_col()
            .gap(theme.section_gap)
            .child(self.render_header(class, cx))
            .child(self.render_tab(class, cx));
        let inset = if class.is_compact() { theme.panel_padding_compact } else { theme.panel_padding };
        // Top-aligned: a stretched column would be clipped to the viewport and never scroll.
        let scroll = div().id(SCROLL_ID).size_full().overflow_y_scroll().flex().justify_center().items_start().px(inset).py(theme.panel_padding).child(column);
        div().dev_id(dev_ids::JOURNEY).size_full().track_focus(&self.focus).bg(theme.bg_app).font_family(theme.font_family_ui.clone()).child(scroll)
    }
}

impl JourneyPanel {
    fn render_tab(&self, class: LayoutClass, cx: &mut Context<Self>) -> AnyElement {
        match self.tab {
            JourneyTab::Character => self.render_character(class, cx).into_any_element(),
            JourneyTab::Quests => self.render_quests(class, cx).into_any_element(),
            JourneyTab::Cabinet => self.render_cabinet().into_any_element(),
            JourneyTab::Pomodoro => self.render_pomodoro(class, cx).into_any_element(),
            JourneyTab::Forest => self.render_forest(cx).into_any_element(),
        }
    }

    /// A click handler that updates this panel.
    pub(super) fn listen(&self, f: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> impl Fn(&mut Window, &mut App) + 'static {
        let entity = self.weak.clone();
        move |_, cx| {
            let _ = entity.update(cx, |this, cx| f(this, cx));
        }
    }
}

/// Two cards beside each other, each at least a card wide, that stack on a narrow window.
fn card_pair(left: impl IntoElement, right: impl IntoElement, theme: &crate::theme::ThemeTokens) -> Div {
    let cell = |child: AnyElement| div().flex_1().min_w(theme.journey_card_min_width).child(child);
    div().w_full().flex().flex_wrap().gap(theme.section_gap).child(cell(left.into_any_element())).child(cell(right.into_any_element()))
}
