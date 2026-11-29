//! The Forest tab: a grove per month, a tree per completed Pomodoro, standing in its season
//! and growing with the days. Hovering a tree tells its day, its length and what it was for;
//! clicking one that worked on a post opens it.

use super::super::events::JourneyAction;
use super::super::panel::JourneyPanel;
use super::super::text::{link_label, tr};
use crate::domain::journey::forest::{groves, Grove, Tree};
use crate::domain::journey::pomodoro::PomodoroLink;
use crate::theme::Gradient;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::day_filter::{format_day, month_label};
use crate::ui::features::journal::render::common::{block_title, caption, surface};
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{Illustration, JourneyArt};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use jiff::civil::Date;
use rust_i18n::t;

const TREE_ID: &str = "journey-tree-";

impl JourneyPanel {
    pub(super) fn render_forest(&self, _cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let groves = groves(&self.data.cycles, self.data.today);
        let total = t!("journey.forest.total", count = self.data.cycles.len()).to_string();
        let empty = groves.is_empty();
        let head = surface(theme)
            .child(block_title(LucideIcon::Sprout, theme.accent_success, tr("journey.forest.title"), theme))
            .child(caption(if empty { tr("journey.forest.empty") } else { total }, theme))
            .child(caption(tr("journey.forest.hint"), theme));
        div().dev_id(dev_ids::JOURNEY_FOREST).w_full().flex().flex_col().gap(theme.section_gap).child(head).children(groves.iter().map(|grove| self.grove_card(grove)))
    }

    fn grove_card(&self, grove: &Grove) -> Div {
        let theme = &self.theme;
        let title = format!("{} {}", month_label(grove.month.month()), grove.month.year());
        let trees: Vec<AnyElement> = grove.trees.iter().map(|tree| self.tree(tree)).collect();
        let count = t!("journey.forest.total", count = trees.len()).to_string();
        surface(theme)
            .child(div().w_full().flex().justify_between().child(div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(title)).child(caption(count, theme)))
            .child(div().w_full().flex().flex_wrap().items_end().justify_center().gap(theme.spacing_2xs).p(theme.spacing_sm).rounded(theme.radius_md).bg(theme.gradient(Gradient::Backdrop)).children(trees))
    }

    /// The trees planted on `day`.
    pub(super) fn trees_on(&self, day: Date) -> Vec<AnyElement> {
        groves(&self.data.cycles, self.data.today).iter().flat_map(|grove| &grove.trees).filter(|tree| tree.cycle.day == day).map(|tree| self.tree(tree)).collect()
    }

    fn tree(&self, tree: &Tree) -> AnyElement {
        let theme = &self.theme;
        let link = tree.cycle.link.clone();
        let mut facts = vec![format_day(tree.cycle.day), t!("journey.minutes", count = tree.cycle.minutes).to_string()];
        facts.extend(link.as_ref().and_then(link_label));
        let tip = facts.join(crate::i18n::COUNT_SEPARATOR);
        let opens = matches!(link, Some(PomodoroLink::Post { .. } | PomodoroLink::Task { .. } | PomodoroLink::Goal { .. }));
        let entity = self.weak.clone();
        div()
            .id(ElementId::Name(format!("{TREE_ID}{}", tree.cycle.id).into()))
            .flex_none()
            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .when(opens, |tree| tree.cursor_pointer())
            .when_some(link, |tree, link| {
                tree.on_click(move |_, _, cx| {
                    let _ = entity.update(cx, |_, cx| cx.emit(JourneyAction::OpenLink(link.clone())));
                })
            })
            .child(Illustration::journey(JourneyArt::Tree(tree.season, tree.stage)).width(theme.journey_tree_size))
            .into_any_element()
    }
}
