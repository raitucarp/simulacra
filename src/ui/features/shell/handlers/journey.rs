//! The journey's events in the shell (WS4): the sources are read and what is new is taken
//! in, saved, and said gently (a toast, a celebration). The backfill is only told, never
//! celebrated. What the user asks for is in `journey_actions`.

use super::super::view::AppView;
use crate::domain::journey::history::Sources;
use crate::domain::journey::{Award, EventKind, Gains, JourneyEvent};
use crate::domain::{Post, PostId};
use crate::ui::features::journey::celebration::Celebration;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;
use std::collections::HashSet;
use std::sync::LazyLock;

/// The shipped demo posts earn nothing.
static SEED_POSTS: LazyLock<HashSet<PostId>> = LazyLock::new(|| crate::state::seed::seed_posts().into_iter().map(|post| post.id).collect());

struct JourneyNotice;

impl AppView {
    /// The user's own posts, as any persona.
    fn journey_posts(&self) -> Vec<&Post> {
        self.state.posts.iter().filter(|post| !SEED_POSTS.contains(&post.id) && self.state.author_of(post).is_human_persona()).collect()
    }

    /// Reads what is new in everything that earns and takes it in.
    pub(in crate::ui::features::shell) fn read_journey(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let today = self.journey_today();
        let news = self.journey.journey.is_backfilled();
        let mut journey = std::mem::take(&mut self.journey.journey);
        let cycles = journey.cycles.clone();
        let sources = Sources {
            posts: self.journey_posts(),
            documents: self.state.documents.iter().collect(),
            reviews: &self.review.deck.log,
            journal: &self.journal.book,
            revisions: &self.arena.book.revisions,
            credences: self.thinking.credences.values().collect(),
            debates: &self.arena.debates,
            experiments: &self.arena.experiments,
            goals: &self.review.learning.records.goals,
            cycles: &cycles,
        };
        let gains = journey.read(&sources, &today);
        self.journey.journey = journey;
        self.keep_gains(&gains, today.now);
        if news {
            self.tell_gains(&gains, window, cx);
        } else if gains.xp > 0 && self.state.preferences().journey.xp_toasts {
            let text = t!("journey.toast.backfilled", level = self.journey.journey.state.level.level).to_string();
            crate::ui::feedback::show(crate::domain::preferences::ToastKind::Notice, Notification::info(text).id::<JourneyNotice>(), window, cx);
        }
        self.journey_changed(cx);
    }

    /// Records `event` at once (what carries no time of its own, such as a ticked to-do).
    pub(in crate::ui::features::shell) fn record_journey_event(&mut self, kind: EventKind, source: String, window: &mut Window, cx: &mut Context<Self>) {
        if !self.journey_enabled() {
            return;
        }
        let today = self.journey_today();
        let gains = self.journey.journey.take_in(vec![JourneyEvent::new(kind, source, today.now)], &today);
        self.keep_gains(&gains, today.now);
        self.tell_gains(&gains, window, cx);
        self.journey_changed(cx);
    }

    /// Queues everything `gains` adds for the vault.
    fn keep_gains(&self, gains: &Gains, now: Timestamp) {
        let Some(db) = self.state.db.as_ref() else { return };
        if !gains.events.is_empty() {
            let _ = db.append_journey_events(gains.events.clone());
        }
        if !gains.records.is_empty() {
            let _ = db.save_journey_quests(gains.records.clone());
        }
        if !gains.awards.is_empty() {
            let _ = db.save_journey_awards(gains.awards.iter().map(|award| award.id()).collect(), now);
        }
        let _ = db.save_journey_profile(self.journey.journey.profile.clone());
    }

    /// Says what was gained, as far as the user wants it said. The toast names no activity,
    /// so a journal entry stays unseen.
    fn tell_gains(&self, gains: &Gains, window: &mut Window, cx: &mut Context<Self>) {
        let prefs = &self.state.preferences().journey;
        if gains.xp > 0 && prefs.xp_toasts {
            crate::ui::feedback::show(crate::domain::preferences::ToastKind::Notice, Notification::success(t!("journey.toast.xp", xp = gains.xp).to_string()).id::<JourneyNotice>(), window, cx);
        }
        if prefs.celebrations {
            let level = gains.level.map(|level| Celebration::Level(level, prefs.class));
            let quests = gains.completed().filter_map(|record| record.line.node(&record.node)).map(Celebration::Quest);
            let awards = gains.awards.iter().copied().map(|award: Award| Celebration::Award(award));
            let all: Vec<Celebration> = level.into_iter().chain(quests).chain(awards).collect();
            self.journey.celebrations.update(cx, |layer, cx| layer.push(all, cx));
        }
    }
}
