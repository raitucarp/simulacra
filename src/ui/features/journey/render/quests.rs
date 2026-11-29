//! The Quests tab: the story lines, the map of the shown one and its node card, the small
//! quests of the day and the week, and the quest log.

use super::super::panel::JourneyPanel;
use super::super::text::{line_name, quest_title, tr};
use super::card_pair;
use crate::domain::journey::quests::{LineId, Period, QuestRecord};
use crate::ui::components::observed;
use crate::ui::components::choice_chip;
use crate::ui::dev_ids;
use crate::ui::features::day_filter::format_day;
use crate::ui::features::journal::render::common::{block_title, caption, control_row, surface};
use crate::ui::icons::LucideIcon;
use crate::ui::responsive::LayoutClass;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

const LOG_ID: &str = "journey-quest-log";

impl JourneyPanel {
    pub(super) fn render_quests(&self, _class: LayoutClass, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(theme.section_gap)
            .child(card_pair(self.small_quest_card(Period::Day), self.small_quest_card(Period::Week), theme))
            .child(self.map_card(cx))
            .children(self.node_card(cx))
            .child(self.quest_log())
    }

    fn map_card(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let chips = self.data.lines.iter().map(|line| {
            let line = *line;
            let id = dev_ids::item(dev_ids::JOURNEY_LINE, line.key());
            observed(choice_chip(id, &line_name(line), self.line == line, theme, self.listen(move |panel, cx| panel.show_line(line, cx))))
        });
        let finished = self.data.quests.is_finished(self.line);
        surface(theme)
            .child(block_title(LucideIcon::Waypoints, theme.accent_brand, tr("journey.quests.map"), theme))
            .child(control_row(theme).children(chips))
            .child(self.quest_map(cx))
            .when(finished, |card| card.child(caption(tr("journey.quests.finished"), theme)))
    }

    /// The stations done, newest first.
    fn quest_log(&self) -> Div {
        let theme = &self.theme;
        let rows: Vec<Div> = self.data.quests.log().into_iter().filter_map(|record| self.log_row(record)).collect();
        let empty = rows.is_empty();
        let list = div().id(LOG_ID).w_full().max_h(theme.journey_log_max_height).overflow_y_scroll().flex().flex_col().gap(theme.spacing_xs).children(rows);
        surface(theme)
            .child(block_title(LucideIcon::BookMarked, theme.accent_dialectic, tr("journey.quests.log"), theme))
            .when(empty, |card| card.child(caption(tr("journey.quests.log_empty"), theme)))
            .when(!empty, |card| card.child(list))
    }

    fn log_row(&self, record: &QuestRecord) -> Option<Div> {
        let theme = &self.theme;
        let node = record.line.node(&record.node)?;
        let day = record.completed_at.map(|at| format_day(crate::time::local_date(at))).unwrap_or_default();
        let line = if record.line == LineId::Atlas { String::new() } else { format!("{}{}", line_name(record.line), crate::i18n::COUNT_SEPARATOR) };
        let row = div().w_full().flex().justify_between().gap(theme.inline_gap).text_size(theme.font_size_xs);
        Some(row.child(div().min_w_0().truncate().text_color(theme.text_primary).child(format!("{line}{}", quest_title(node)))).child(div().flex_none().text_color(theme.text_muted).child(day)))
    }
}
