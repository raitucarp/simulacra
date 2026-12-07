//! What the shell keeps for "Agent from a description": the open sheet, its prompt box and
//! free-text tweak, the running request and the counter that drops stale replies.

use super::view::AppView;
use crate::agent::post_actions::CancelToken;
use crate::state::forge::conjure::{PanelRequest, SpecRequest, Tweak};
use crate::ui::features::conjure::ConjureSheet;
use gpui_kit::component::input::TextareaState;
use gpui_kit::*;

/// Rows of the prompt box (shortest, tallest) and of the tweak line.
const PROMPT_ROWS: (usize, usize) = (4, 7);
const TWEAK_ROWS: (usize, usize) = (1, 2);

/// One request to the model, kept with its reply so the reply lands where it belongs.
#[derive(Debug, Clone)]
pub(super) enum ConjureAsk {
    Spec(SpecRequest),
    Panel(PanelRequest),
    /// Regenerates only what the tweak touches, on the current preview.
    Tweak(Tweak),
}

/// "Agent from a description" state of the window.
pub struct ConjureUi {
    pub sheet: Option<ConjureSheet>,
    pub prompt: Entity<TextareaState>,
    pub tweak: Entity<TextareaState>,
    pub focus: FocusHandle,
    pub(super) cancel: Option<CancelToken>,
    /// Bumped on every request, stop and close; a reply only lands if its number is current.
    pub(super) ticket: u64,
    /// The request held back by quiet hours, sent by "Generate anyway".
    pub(super) held: Option<ConjureAsk>,
    /// The user chose "Generate anyway" while this sheet was open.
    pub(super) quiet_ok: bool,
}

impl ConjureUi {
    pub(super) fn new(window: &mut Window, cx: &mut Context<AppView>) -> Self {
        let prompt = cx.new(|cx| TextareaState::new(window, cx).auto_grow(PROMPT_ROWS.0, PROMPT_ROWS.1));
        let tweak = cx.new(|cx| TextareaState::new(window, cx).auto_grow(TWEAK_ROWS.0, TWEAK_ROWS.1));
        Self { sheet: None, prompt, tweak, focus: cx.focus_handle(), cancel: None, ticket: 0, held: None, quiet_ok: false }
    }

    /// Stops the running request and forgets its reply.
    pub(super) fn cancel_running(&mut self) {
        if let Some(cancel) = self.cancel.take() {
            cancel.cancel();
        }
        self.ticket += 1;
    }
}
