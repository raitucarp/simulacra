//! The day's and the week's quests: what each asks for, how far it is, and its reward. One
//! that is not finished simply passes; it is never counted against anyone.

use super::super::data::SmallQuest;
use super::super::panel::JourneyPanel;
use super::super::text::{objective_label, progress_text, reward_text, tr};
use crate::domain::journey::quests::Period;
use crate::theme::{Gradient, ThemeTokens};
use crate::ui::features::journal::render::common::{block_title, caption, surface};
use crate::ui::components::progress_line;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

/// One small quest as a row with its bar.
pub(in crate::ui::features::journey) fn small_quest_row(quest: &SmallQuest, theme: &ThemeTokens) -> Div {
    let objective = quest.quest.objective;
    let (icon, colour) = if quest.is_done() { (LucideIcon::CircleCheck, theme.accent_success) } else { (LucideIcon::Target, theme.text_muted) };
    let share = quest.progress as f32 / objective.count.max(1) as f32;
    let facts = format!("{}{}{}", progress_text(quest.progress, objective.count), crate::i18n::COUNT_SEPARATOR, reward_text(quest.quest.reward()));
    let label = div()
        .w_full()
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .child(Icon::new(icon).flex_none().size(theme.icon_size_sm).text_color(colour))
        .child(div().flex_1().min_w_0().text_size(theme.font_size_xs).text_color(theme.text_primary).child(objective_label(&objective)))
        .child(div().flex_none().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(facts));
    div().w_full().flex().flex_col().gap(theme.spacing_2xs).child(label).child(progress_line(format!("journey-quest-{:?}", quest.quest), share, if quest.is_done() { Gradient::Success } else { Gradient::Journey }, theme))
}

impl JourneyPanel {
    pub(super) fn small_quest_card(&self, period: Period) -> Div {
        let theme = &self.theme;
        let (icon, title, hint) = match period {
            Period::Day => (LucideIcon::Sun, "journey.quests.today", "journey.quests.today_hint"),
            Period::Week => (LucideIcon::CalendarRange, "journey.quests.week", "journey.quests.week_hint"),
        };
        let rows = self.data.small_quests.iter().filter(|quest| quest.quest.period == period).map(|quest| small_quest_row(quest, theme));
        surface(theme).child(block_title(icon, theme.warning, tr(title), theme)).children(rows).child(caption(tr(hint), theme))
    }
}
