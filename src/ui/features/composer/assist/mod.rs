//! Live syntax for a post editor, the way X and Threads do it: typing `@`, `#` or `[[` opens a
//! popover at the caret with the agents, tags or posts that fit (↑/↓ choose, Enter or Tab
//! insert, Esc closes), and every finished mention, tag and link turns into a live token as
//! soon as the caret leaves it.
//!
//! One [`ComposeAssist`] serves one text area. It renders only its own popover, so a keystroke
//! never re-renders the window; what it offers comes from the [`AssistSources`] global.

mod choose; // ↑/↓, Enter/Tab, Esc and clicks
mod keys;
mod live; // finished mentions, tags and links as tokens
mod popover;
mod source;
mod styled; // tokens in read-only text: the free compose preview
mod tokens;

pub use keys::assist_keys;
pub use source::{AssistSource, AssistSources};
use source::{LINK_TOKEN, MENTION_TOKEN, TAG_TOKEN};
pub use styled::{link_labels, styled_tokens};
pub use tokens::assist_token;

use crate::domain::compose::assist::{rank, Candidate, Trigger, TriggerKind};
use crate::theme::ThemeTokens;
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::*;
use std::rc::Rc;

/// The popover while it is open: what is being completed, the fitting rows and the chosen one.
struct Open {
    trigger: Trigger,
    rows: Vec<Candidate>,
    selected: usize,
}

/// Live tokens and the suggestion popover of one text area.
pub struct ComposeAssist {
    input: Entity<TextareaState>,
    theme: ThemeTokens,
    open: Option<Open>,
    /// What the source offered for the trigger starting at that byte (asked once per trigger).
    pool: Option<(TriggerKind, usize, Rc<[Candidate]>)>,
    /// The trigger Esc closed: it stays closed until another one is typed.
    dismissed: Option<usize>,
    /// The caret and text length last looked at, so caret moves reopen or close the popover.
    seen: (usize, usize),
    /// Frames to re-render after opening, so the popover follows the caret's fresh layout.
    settle: u8,
    _subscriptions: [Subscription; 2],
}

impl ComposeAssist {
    pub fn new(input: Entity<TextareaState>, theme: ThemeTokens, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let events = cx.subscribe_in(&input, window, Self::on_input_event);
        let moves = cx.observe_in(&input, window, |this, _, window, cx| this.on_caret_moved(window, cx));
        Self { input, theme, open: None, pool: None, dismissed: None, seen: (0, 0), settle: 0, _subscriptions: [events, moves] }
    }

    pub fn set_theme(&mut self, theme: &ThemeTokens, cx: &mut Context<Self>) {
        if &self.theme != theme {
            self.theme = theme.clone();
            cx.notify();
        }
    }

    /// Whether the popover is showing.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    fn on_input_event(&mut self, _: &Entity<TextareaState>, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            InputEvent::Change => {
                self.refresh_tokens(cx);
                self.refresh_popover(window, cx);
            }
            InputEvent::Focus => self.refresh_popover(window, cx),
            InputEvent::Blur => self.close(cx),
            InputEvent::PressEnter { .. } => {}
        }
    }

    /// A click or an arrow key moved the caret without an edit.
    fn on_caret_moved(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.input.read(cx);
        let seen = (state.cursor(), state.value().len());
        if seen != self.seen {
            self.refresh_popover(window, cx);
        }
    }

    /// Opens, updates or closes the popover for the token at the caret.
    fn refresh_popover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (text, caret, selection, focused) = {
            let state = self.input.read(cx);
            (state.value(), state.cursor(), state.selected_range(), state.focus_handle(cx).is_focused(window))
        };
        self.seen = (caret, text.len());
        let trigger = crate::domain::compose::assist::trigger_at(&text, caret).filter(|_| focused && selection.is_empty());
        if trigger.as_ref().map(|t| t.range.start) != self.dismissed {
            self.dismissed = None;
        }
        let Some(trigger) = trigger.filter(|t| self.dismissed != Some(t.range.start)) else {
            return self.close(cx);
        };
        let pool = self.pool_for(&trigger, cx);
        let rows = rank(&pool, &trigger.query);
        if rows.is_empty() {
            return self.close(cx);
        }
        let was = self.open.take();
        let opened = was.as_ref().is_none_or(|was| was.trigger.range.start != trigger.range.start);
        let selected = was.and_then(|was| was.rows.get(was.selected).and_then(|chosen| rows.iter().position(|row| row.insert == chosen.insert))).unwrap_or(0);
        if opened {
            self.settle = 2;
        }
        self.open = Some(Open { trigger, rows, selected });
        cx.notify();
    }

    /// What the source offers for `trigger`, asked once while it is being typed.
    fn pool_for(&mut self, trigger: &Trigger, cx: &App) -> Rc<[Candidate]> {
        match &self.pool {
            Some((kind, start, pool)) if *kind == trigger.kind && *start == trigger.range.start => pool.clone(),
            _ => {
                let pool: Rc<[Candidate]> = cx.try_global::<AssistSources>().map(|sources| sources.0.candidates(trigger.kind, cx)).unwrap_or_default().into();
                self.pool = Some((trigger.kind, trigger.range.start, pool.clone()));
                pool
            }
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        if self.open.take().is_some() {
            cx.notify();
        }
    }
}
