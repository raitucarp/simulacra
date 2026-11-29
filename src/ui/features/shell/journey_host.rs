//! Journey wiring of the shell (WS4): the journey (loaded once from the vault), its screen,
//! the Pomodoro clock and the celebrations, kept in step with everything that earns. The
//! sources are read when one of them changed; the first reading is the backfill. Journal,
//! focus and Pomodoro data stays on the Journey screen: nothing here feeds the stream, the
//! index, Insights or agents.

use super::view::AppView;
use crate::domain::journey::pomodoro::PomodoroPlan;
use crate::domain::journey::quests::QuestBook;
use crate::domain::journey::{AwardBook, Journey, Today};
use crate::domain::preferences::JourneyPrefs;
use crate::state::AppState;
use crate::ui::features::journey::celebration::CelebrationLayer;
use crate::ui::features::journey::{JourneyData, JourneyPanel, PomodoroClock};
use gpui_kit::*;
use jiff::civil::Date;
use jiff::Timestamp;

/// What the sources were last read at: posts, documents, review answers, journal, beliefs,
/// resolved predictions, Arena records, learning goals, cycles, day, class and quest count.
type Stamp = (u64, usize, usize, u64, usize, usize, u64, u64, usize, Date, JourneyPrefs);
/// What the screen's data was last built from: the journey, what was read, the persona and
/// the open thought.
type DataStamp = (u64, Option<Stamp>, String, Option<String>);

/// The journey and its views.
pub struct JourneyHost {
    pub journey: Journey,
    pub panel: Entity<JourneyPanel>,
    pub clock: Entity<PomodoroClock>,
    pub celebrations: Entity<CelebrationLayer>,
    /// Bumped on every change of the journey.
    pub(super) version: u64,
    stamp: Option<Stamp>,
    data_stamp: Option<DataStamp>,
}

/// The journey of `state`'s vault, seen on `day`.
fn restored(state: &AppState, day: Date) -> Journey {
    let load = |db: &crate::storage::Vault| db.load_journey().map_err(|err| eprintln!("simulacra: journey not loaded: {err}")).ok();
    let rows = state.db.as_ref().and_then(load).unwrap_or_default();
    Journey::restored(rows.events, AwardBook::new(rows.awards), QuestBook(rows.quests), rows.profile, rows.cycles, day)
}

impl JourneyHost {
    pub(super) fn new(state: &AppState, window: &mut Window, cx: &mut Context<AppView>) -> (Self, Vec<Subscription>) {
        let day = super::journal_host::journal_today();
        let theme = state.theme_tokens.clone();
        let plan = PomodoroPlan::of(&state.preferences().journey);
        let clock = cx.new(|_| PomodoroClock::new(plan, theme.clone()));
        let panel = cx.new(|cx| JourneyPanel::new(JourneyData::empty(day), clock.clone(), theme.clone(), cx));
        let celebrations = cx.new(|_| CelebrationLayer::new(theme));
        let subscriptions = vec![
            cx.subscribe_in(&panel, window, AppView::handle_journey_action),
            cx.subscribe_in(&clock, window, AppView::handle_clock_event),
            cx.observe(&celebrations, |_, _, cx| cx.notify()),
        ];
        (Self { journey: restored(state, day), panel, clock, celebrations, version: 0, stamp: None, data_stamp: None }, subscriptions)
    }
}

impl AppView {
    /// Whether the Journey is on (Settings › Journey).
    pub(crate) fn journey_enabled(&self) -> bool {
        self.state.preferences().journey.enabled
    }

    /// The day and what the user chose.
    pub(super) fn journey_today(&self) -> Today {
        let prefs = &self.state.preferences().journey;
        Today { day: super::journal_host::journal_today(), now: Timestamp::now(), class: prefs.class, daily_quests: prefs.daily_quests as usize }
    }

    /// Render hook: the theme, what is new in the sources, and fresh data for the screen.
    pub(super) fn sync_journey(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.journey_enabled() {
            self.journey.clock.update(cx, |clock, cx| clock.reset(cx));
            return;
        }
        let theme = self.theme.clone();
        let plan = PomodoroPlan::of(&self.state.preferences().journey);
        self.journey.panel.update(cx, |panel, cx| panel.set_theme(&theme, cx));
        self.journey.celebrations.update(cx, |layer, _| layer.set_theme(&theme));
        self.journey.clock.update(cx, |clock, cx| {
            clock.set_theme(&theme, cx);
            clock.set_plan(plan, cx);
        });
        let stamp = self.journey_stamp();
        if self.journey.stamp.as_ref() != Some(&stamp) {
            self.journey.stamp = Some(stamp);
            self.read_journey(window, cx);
        }
        self.sync_journey_data(cx);
    }

    fn journey_stamp(&self) -> Stamp {
        let resolved = self.thinking.credences.values().filter(|credence| credence.resolved_at.is_some()).count();
        (
            self.state.index.revision(),
            self.state.documents.len(),
            self.review.deck.log.len(),
            self.journal.version,
            self.arena.book.revisions.len(),
            resolved,
            self.arena.version,
            self.review.version,
            self.journey.journey.cycles.len(),
            super::journal_host::journal_today(),
            self.state.preferences().journey.clone(),
        )
    }

    fn sync_journey_data(&mut self, cx: &mut Context<Self>) {
        let name = self.state.current_profile().map(|profile| profile.name.clone()).unwrap_or_default();
        let open = self.feed.selected_thread_post_id.as_ref().map(|id| id.as_str().to_string());
        let stamp = (self.journey.version, self.journey.stamp.clone(), name.clone(), open);
        if self.journey.data_stamp.as_ref() == Some(&stamp) {
            return;
        }
        self.journey.data_stamp = Some(stamp);
        let data = JourneyData::of(&self.journey.journey, &self.journey_today(), name, self.pomodoro_links());
        self.journey.panel.update(cx, |panel, cx| panel.set_data(data, cx));
    }

    /// Marks the journey changed, so the screen is rebuilt on the next frame.
    pub(super) fn journey_changed(&mut self, cx: &mut Context<Self>) {
        self.journey.version += 1;
        cx.notify();
    }
}
