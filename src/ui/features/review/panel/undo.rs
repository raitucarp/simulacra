//! "Undo last answer" (U-09): a grade given by mistake in a session is taken back. The item
//! comes back to be answered again, the session counts it as unanswered, and the shell puts
//! the item's schedule back and drops the logged answer.

use super::{ReviewPanel, Screen};
use crate::domain::review::Stage;
use crate::ui::features::review::events::ReviewEvent;
use gpui_kit::Context;

impl ReviewPanel {
    /// Whether the last grade of the session can be taken back.
    pub(in crate::ui::features::review) fn can_undo_answer(&self) -> bool {
        self.answered.is_some()
    }

    /// Takes the last grade back: its item is shown again from its prompt.
    pub(in crate::ui::features::review) fn undo_answer(&mut self, cx: &mut Context<Self>) {
        let Some(before) = self.answered.take() else { return };
        let Some(item_id) = before.current().cloned() else { return };
        self.session = crate::domain::review::Session { stage: Stage::Prompt, ..before };
        self.screen = Screen::Session;
        self.prepare_drill();
        cx.emit(ReviewEvent::UndoAnswer(item_id));
        cx.notify();
    }
}
