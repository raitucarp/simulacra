//! The Journey screen entity: the open tab, the story line and node looked at, and the data
//! the shell hands over. Changes go out as [`JourneyAction`]s.

use super::clock::PomodoroClock;
use super::data::JourneyData;
use super::events::JourneyAction;
use super::tab::JourneyTab;
use crate::domain::journey::quests::{LineId, QuestNode};
use crate::theme::ThemeTokens;
use gpui_kit::{Context, Entity, EventEmitter, FocusHandle, Subscription, WeakEntity};

/// The Journey screen.
pub struct JourneyPanel {
    pub(super) theme: ThemeTokens,
    pub(super) data: JourneyData,
    pub(super) tab: JourneyTab,
    /// The story line on the map.
    pub(super) line: LineId,
    /// The node whose card is shown (`None`: the one the user is at).
    pub(super) node: Option<&'static str>,
    pub(super) clock: Entity<PomodoroClock>,
    pub(super) focus: FocusHandle,
    pub(super) weak: WeakEntity<Self>,
    _subscription: Subscription,
}

impl EventEmitter<JourneyAction> for JourneyPanel {}

impl JourneyPanel {
    pub fn new(data: JourneyData, clock: Entity<PomodoroClock>, theme: ThemeTokens, cx: &mut Context<Self>) -> Self {
        let subscription = cx.observe(&clock, |panel, _, cx| {
            if panel.tab == JourneyTab::Pomodoro {
                cx.notify();
            }
        });
        Self {
            theme,
            data,
            tab: JourneyTab::default(),
            line: LineId::Atlas,
            node: None,
            clock,
            focus: cx.focus_handle(),
            weak: cx.entity().downgrade(),
            _subscription: subscription,
        }
    }

    /// Swaps in fresh data; a line no longer told gives way to the main one.
    pub fn set_data(&mut self, data: JourneyData, cx: &mut Context<Self>) {
        if data != self.data {
            if !data.lines.contains(&self.line) {
                (self.line, self.node) = (LineId::Atlas, None);
            }
            self.data = data;
            cx.notify();
        }
    }

    pub fn set_theme(&mut self, theme: &ThemeTokens, cx: &mut Context<Self>) {
        if &self.theme != theme {
            self.theme = theme.clone();
            cx.notify();
        }
    }

    /// Shows `tab`.
    pub fn show(&mut self, tab: JourneyTab, cx: &mut Context<Self>) {
        self.tab = tab;
        cx.notify();
    }

    pub(super) fn show_line(&mut self, line: LineId, cx: &mut Context<Self>) {
        (self.line, self.node) = (line, None);
        cx.notify();
    }

    pub(super) fn show_node(&mut self, node: &'static str, cx: &mut Context<Self>) {
        self.node = Some(node);
        cx.notify();
    }

    /// The node whose card is shown: the one picked, the one the user is at, or the last of
    /// a finished line.
    pub(super) fn shown_node(&self) -> Option<&'static QuestNode> {
        let quests = &self.data.quests;
        let picked = self.node.and_then(|id| self.line.node(id));
        let current = || quests.current(self.line).map(|(node, _)| node);
        let last = || self.line.nodes().iter().rev().find(|node| quests.record(self.line, node.id).is_some());
        picked.or_else(current).or_else(last).or_else(|| self.line.nodes().first())
    }
}
