//! The card of a quest node: its scene, its piece of the story, what it asks for with the
//! progress of each, and the roads to choose between once it is done.

use super::super::events::JourneyAction;
use super::super::panel::JourneyPanel;
use super::super::text::{choice_label, objective_label, progress_text, quest_story, quest_title, reward_text, tr};
use crate::domain::journey::quests::{Choice, Next, NodeState, QuestNode};
use crate::theme::Gradient;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::journal::render::common::{caption, control_row, prose, small_button, surface};
use crate::ui::components::progress_line;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{Illustration, JourneyArt};
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

impl JourneyPanel {
    /// The card of the shown node.
    pub(super) fn node_card(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let theme = &self.theme;
        let node = self.shown_node()?;
        let state = self.data.quests.state_of(self.line, node);
        let scene = Illustration::journey(JourneyArt::Scene(node.scene)).width(theme.journey_scene_width);
        let title = div().text_size(theme.font_size_md).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(quest_title(node));
        let ahead = state == NodeState::Ahead;
        let words = div()
            .flex_1()
            .min_w(theme.journey_stat_width)
            .flex()
            .flex_col()
            .gap(theme.spacing_xs)
            .child(title)
            .child(if ahead { caption(tr("journey.quests.ahead"), theme) } else { prose(quest_story(node), theme) })
            .child(caption(reward_text(node.reward), theme));
        let card = surface(theme)
            .child(div().w_full().flex().flex_wrap().items_center().gap(theme.stack_gap).when(!ahead, |row| row.child(scene)).child(words))
            .children(self.objective_rows(node, state))
            .children(self.roads_offered(node, state, cx));
        Some(div().dev_id(dev_ids::JOURNEY_NODE_CARD).w_full().child(card).into_any_element())
    }

    /// What the node asks for, each with its bar.
    fn objective_rows(&self, node: &QuestNode, state: NodeState) -> Vec<Div> {
        let theme = &self.theme;
        let counts = self.data.objectives.get(&(self.line, node.id.to_string()));
        let row = |(i, objective): (usize, &crate::domain::journey::quests::Objective)| {
            let done = match state {
                NodeState::Done | NodeState::Choosing => objective.count,
                NodeState::Active => counts.and_then(|counts| counts.get(i)).copied().unwrap_or_default(),
                NodeState::Ahead => 0,
            };
            let label = div()
                .w_full()
                .flex()
                .justify_between()
                .gap(theme.inline_gap)
                .text_size(theme.font_size_xs)
                .text_color(theme.text_secondary)
                .child(div().min_w_0().child(objective_label(objective)))
                .child(div().flex_none().child(progress_text(done, objective.count)));
            div().w_full().flex().flex_col().gap(theme.spacing_2xs).child(label).child(progress_line(("journey-objective", i), done as f32 / objective.count.max(1) as f32, Gradient::Journey, theme))
        };
        if state == NodeState::Ahead { Vec::new() } else { node.objectives.iter().enumerate().map(row).collect() }
    }

    /// The choice of a done node: one button per road.
    fn roads_offered(&self, node: &QuestNode, state: NodeState, cx: &mut Context<Self>) -> Option<Div> {
        let theme = &self.theme;
        let Next::Choice(roads) = node.next else { return None };
        if state != NodeState::Choosing {
            let taken = self.data.quests.record(self.line, node.id).and_then(|record| record.choice.clone())?;
            return Some(caption(rust_i18n::t!("journey.quests.road_taken", road = choice_label(&taken)).to_string(), theme));
        }
        let buttons: Vec<AnyElement> = roads.iter().map(|road| self.road_button(node, road, cx)).collect();
        Some(div().w_full().flex().flex_col().gap(theme.spacing_xs).child(caption(tr("journey.quests.choose"), theme)).child(control_row(theme).children(buttons)))
    }

    fn road_button(&self, node: &QuestNode, road: &Choice, cx: &mut Context<Self>) -> AnyElement {
        let action = JourneyAction::TakeRoad { line: self.line, node: node.id.to_string(), choice: road.key.to_string() };
        small_button(dev_ids::item(dev_ids::JOURNEY_ROAD, road.key), LucideIcon::Split, choice_label(road.key))
            .primary()
            .on_click(cx.listener(move |panel, _, _, cx| {
                panel.node = None;
                cx.emit(action.clone());
            }))
            .into_any_element()
    }
}
