//! The right-sidebar card: the level, the way to the next one, and today's quests. Quests
//! about the journal or focus are private, so they are only counted here and shown on the
//! Journey screen.

use super::data::SmallQuest;
use super::render::small_quest_row;
use super::text::{class_title, tr};
use crate::domain::journey::quests::Period;
use crate::domain::journey::{JourneyClass, LevelProgress};
use crate::theme::{Gradient, ThemeTokens};
use crate::ui::components::observed;
use crate::ui::dev_ids;
use crate::ui::features::journal::render::common::{caption};
use crate::ui::components::progress_line;
use crate::ui::illustration::{Illustration, JourneyArt};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// What the card shows.
#[derive(Clone)]
pub struct JourneyWidget {
    pub level: LevelProgress,
    pub class: JourneyClass,
    pub quests: Vec<SmallQuest>,
    pub on_open: Rc<dyn Fn(&mut Window, &mut App)>,
}

/// Today's quests that may be shown outside the Journey screen, and how many may not.
pub fn shareable(quests: &[SmallQuest]) -> (Vec<SmallQuest>, usize) {
    let today = || quests.iter().filter(|quest| quest.quest.period == Period::Day);
    let shown: Vec<SmallQuest> = today().filter(|quest| !quest.quest.objective.metric.is_private()).copied().collect();
    let hidden = today().count() - shown.len();
    (shown, hidden)
}

impl JourneyWidget {
    /// The card.
    pub fn render(self, theme: &ThemeTokens) -> AnyElement {
        let (shown, hidden) = shareable(&self.quests);
        let level = div().text_size(theme.font_size_label).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("journey.level", level = self.level.level).to_string());
        let words = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(level).child(caption(class_title(self.class, self.level.level), theme));
        let head = div()
            .w_full()
            .flex()
            .items_center()
            .gap(theme.inline_gap)
            .child(Illustration::journey(JourneyArt::Emblem(self.class)).width(theme.avatar_size_md))
            .child(words);
        let (on_open, hover) = (self.on_open, theme.hover_bg);
        let card = div()
            .id(dev_ids::JOURNEY_WIDGET)
            .w_full()
            .flex()
            .flex_col()
            .gap(theme.spacing_sm)
            .p(theme.spacing_sm)
            .rounded(theme.radius_md)
            .border(theme.border_width_hairline)
            .border_color(theme.border_subtle)
            .bg(theme.bg_card)
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .on_click(move |_, window, cx| on_open(window, cx))
            .child(head)
            .child(progress_line("journey-widget-level", self.level.share(), Gradient::Journey, theme))
            .children(shown.iter().map(|quest| small_quest_row(quest, theme)))
            .when(hidden > 0, |card| card.child(caption(t!("journey.widget.private", count = hidden).to_string(), theme)));
        observed(card.tooltip(|window, cx| gpui_kit::component::tooltip::Tooltip::new(tr("journey.widget.open")).build(window, cx))).into_any_element()
    }
}
