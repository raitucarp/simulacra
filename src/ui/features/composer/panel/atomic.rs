//! sb E1: the atomic-note hint of the composer. A pause in typing (debounced) re-checks the
//! focused draft with the pure linter; the hint shows under that draft when the check finds
//! something, can be dismissed for this composition, and offers to split the draft into one
//! post per claim. It never blocks posting, and Settings › Reading & Writing turns it off.

use super::{ComposerModalMode, ComposerModalPanel};
use crate::domain::compose::{line_at, split_line_with};
use crate::domain::thinking::atomic::findings::score_of;
use crate::domain::thinking::atomic::{check_atomicity, split_proposal, AtomicReport, Finding};
use crate::import::segment::SentenceLocale;
use crate::ui::features::composer::modal::AtomicHintView;
use gpui_kit::*;
use std::rc::Rc;
use std::time::Duration;

/// Quiet time after the last keystroke before the draft is checked.
const DEBOUNCE: Duration = Duration::from_millis(650);
/// Drafts shorter than this (characters) are not checked yet.
const MIN_CHECK_CHARS: usize = 24;

/// What the hint knows.
#[derive(Default)]
pub(crate) struct AtomicHintState {
    pub enabled: bool,
    pub locale: SentenceLocale,
    /// The checked draft and its report, while it has something to say.
    pub report: Option<(usize, AtomicReport)>,
    pub dismissed: bool,
    /// In free compose, the raw line the report is about (the line at the cursor: one post).
    line: usize,
    task: Option<Task<()>>,
}

/// The report without "too short": a post is capped at a few hundred characters and a thread part or a
/// quick note is short on purpose, so while writing that finding only nags (Q3). The vault
/// and the Insights checks still report it.
fn without_length_nag(mut report: AtomicReport) -> AtomicReport {
    report.findings.retain(|finding| !matches!(finding, Finding::TooShort { .. }));
    report.score = score_of(&report.findings);
    report
}

impl ComposerModalPanel {
    /// Turns the hint on or off and sets the sentence rules of the reading language.
    pub fn set_atomic_hints(&mut self, enabled: bool, locale: SentenceLocale, cx: &mut Context<Self>) {
        if self.atomic.enabled != enabled || self.atomic.locale != locale {
            (self.atomic.enabled, self.atomic.locale) = (enabled, locale);
            self.atomic.report = None;
            cx.notify();
        }
    }

    /// Re-checks the focused draft once typing pauses.
    pub(super) fn schedule_atomic_hint(&mut self, cx: &mut Context<Self>) {
        if !self.atomic.enabled || self.atomic.dismissed {
            return;
        }
        self.atomic.task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(DEBOUNCE).await;
            let _ = this.update(cx, |panel, cx| panel.refresh_atomic_hint(cx));
        }));
    }

    fn refresh_atomic_hint(&mut self, cx: &mut Context<Self>) {
        let index = self.active_draft.min(self.drafts.len().saturating_sub(1));
        let text = self.atomic_text(index, cx);
        let report = (text.trim().chars().count() >= MIN_CHECK_CHARS).then(|| without_length_nag(check_atomicity(&text, self.atomic.locale)));
        let worth_showing = report.filter(|report| !report.findings.is_empty() || report.claims.len() > 1);
        self.atomic.report = worth_showing.map(|report| (index, report));
        cx.notify();
    }

    fn dismiss_atomic_hint(&mut self, cx: &mut Context<Self>) {
        (self.atomic.dismissed, self.atomic.report) = (true, None);
        cx.notify();
    }

    /// The text the hint checks: the draft, or in free compose the line at the cursor.
    fn atomic_text(&mut self, index: usize, cx: &App) -> String {
        let Some(input) = self.drafts.get(index).map(|slot| slot.input.read(cx)) else { return String::new() };
        if !self.free.on {
            return input.value().to_string();
        }
        let (line, words) = line_at(&input.value(), input.cursor());
        self.atomic.line = line;
        words
    }

    /// Replaces the checked draft with one draft per claim; in free compose, the checked line
    /// with one line per claim in the same editor, where the line was (U-06: the extra editors
    /// it used to make were never posted).
    fn split_atomic(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((index, _)) = self.atomic.report.take() else { return };
        let Some(input) = self.drafts.get(index).map(|slot| slot.input.clone()) else { return };
        let (text, locale) = (input.read(cx).value().to_string(), self.atomic.locale);
        if !self.free.on {
            return self.replace_draft(index, split_proposal(&text, locale), window, cx);
        }
        let split = split_line_with(&text, self.atomic.line, |words| split_proposal(words, locale));
        input.update(cx, |state, cx| state.set_value(split, window, cx));
        cx.notify();
    }

    /// The hint the dialog draws, if any.
    pub(super) fn atomic_hint_view(&self, cx: &Context<Self>) -> Option<AtomicHintView> {
        let (draft, report) = self.atomic.report.clone().filter(|_| self.atomic.enabled && !self.atomic.dismissed && !self.is_editing() && !self.preview)?; // U-06: an edit saves one post, so no Split; nor into text the preview hides
        let (split, dismiss) = (cx.entity().downgrade(), cx.entity().downgrade());
        Some(AtomicHintView {
            draft,
            report,
            on_split: Rc::new(move |window, cx| {
                let _ = split.update(cx, |panel, cx| panel.split_atomic(window, cx));
            }),
            on_dismiss: Rc::new(move |_, cx| {
                let _ = dismiss.update(cx, |panel, cx| panel.dismiss_atomic_hint(cx));
            }),
        })
    }

    /// Opens the composer in `mode` with `drafts` already written (the atomic split of a post).
    pub fn open_with_drafts(&mut self, mode: ComposerModalMode, drafts: Vec<String>, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open(mode, window, cx) {
            return; // U-01: a busy window keeps its work
        }
        self.replace_draft(0, drafts, window, cx);
        self.focus_draft(0, window, cx);
        self.mark_pristine(cx); // U-01: the split is where it starts
    }

    /// Forgets the hint (a new composition starts).
    pub(super) fn reset_atomic_hint(&mut self) {
        (self.atomic.report, self.atomic.dismissed, self.atomic.task) = (None, false, None);
    }
}
