//! The cadence card and the Journey card of the right sidebar (WS4): which days count (posts
//! alone, unless Settings › Journey adds reviews or focus; never the journal), which view is
//! shown, and the level with today's quests.

use super::binder::Binder;
use super::view::AppView;
use crate::domain::activity::{local_date, ActivityHeatmap};
use crate::domain::journal::activity::review_sessions_by_day;
use crate::domain::preferences::{CadenceView, Choice, JourneyField, SettingField, SettingValue};
use crate::ui::features::journey::data::SmallQuest;
use crate::ui::features::journey::widget::JourneyWidget;
use crate::ui::features::sidebar_right::heatmap::HeatmapParams;
use gpui_kit::*;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use std::rc::Rc;

impl AppView {
    /// Whether the cadence counts posts alone.
    fn cadence_is_posts_only(&self) -> bool {
        let prefs = &self.state.preferences().journey;
        !prefs.enabled || !(prefs.count_reviews || prefs.count_focus)
    }

    /// The days of the cadence card.
    pub(super) fn cadence_heatmap(&self) -> ActivityHeatmap {
        if self.cadence_is_posts_only() {
            return self.state.current_activity_heatmap();
        }
        let prefs = &self.state.preferences().journey;
        let tz = TimeZone::system();
        let mut days: Vec<Date> = self.state.current_network_posts().map(|post| local_date(post, &tz)).collect();
        if prefs.count_reviews {
            let network = &self.state.active_network_id;
            let answers: Vec<_> = self.review.deck.log.iter().filter(|entry| &entry.network_id == network).map(|entry| (entry.day, entry.reviewed_at)).collect();
            days.extend(review_sessions_by_day(&answers).into_iter().flat_map(|(day, sessions)| std::iter::repeat_n(day, sessions)));
        }
        if prefs.count_focus {
            days.extend(self.journal.book.sessions.iter().map(|session| session.day));
            days.extend(self.journey.journey.cycles.iter().map(|cycle| cycle.day));
        }
        ActivityHeatmap::of_days(days, crate::time::local_now().date())
    }

    pub(super) fn cadence_params<'a>(&self, heatmap: &'a ActivityHeatmap, bind: &Binder) -> HeatmapParams<'a> {
        let prefs = &self.state.preferences().journey;
        HeatmapParams {
            heatmap,
            selected: self.state.feed_day_filter,
            on_click_day: Rc::new(bind.with(Self::toggle_calendar_day)),
            view: prefs.shown_cadence_view(),
            on_pick_view: prefs.enabled.then(|| Rc::new(bind.with(Self::pick_cadence_view)) as _),
            posts_only: self.cadence_is_posts_only(),
        }
    }

    fn pick_cadence_view(&mut self, view: CadenceView, window: &mut Window, cx: &mut Context<Self>) {
        self.edit_preference(SettingField::Journey(JourneyField::CadenceView), SettingValue::Choice(view.key()), window, cx);
    }

    /// The Journey card, while the Journey is on.
    pub(super) fn journey_widget(&self, bind: &Binder) -> Option<JourneyWidget> {
        if !self.journey_enabled() {
            return None;
        }
        let (journey, today) = (&self.journey.journey, self.journey_today());
        let quests = journey.small_quests(&today).into_iter().map(|quest| SmallQuest { progress: quest.progress(&journey.events), quest }).collect();
        let on_open = Rc::new(bind.act(|this, window, cx| this.open_journey(None, window, cx)));
        Some(JourneyWidget { level: journey.state.level, class: today.class, quests, on_open })
    }
}
