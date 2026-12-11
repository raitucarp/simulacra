//! Esc in the writing window closes the innermost layer first (U-01). Menus, the text menu and
//! the suggestion list take Esc themselves; what reaches the panel closes, in turn, the symbol
//! search, the to-do help card, the folded-out style rows, then any option row that holds
//! nothing (feeling, lock, schedule, link, image path), and only then the window itself,
//! through the guarded close that asks before discarding work. A row holding a choice is
//! never closed by Esc, since closing it would drop the choice.

use super::ComposerModalPanel;
use gpui_kit::*;

impl ComposerModalPanel {
    /// Esc: closes the innermost open layer, else asks to close the window.
    pub fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.close_layer(window, cx) {
            self.focus_open(window, cx);
            return cx.notify();
        }
        self.request_close(window, cx);
    }

    /// Closes the innermost layer that can go without losing anything; whether one did.
    fn close_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let empty = |input: &Entity<gpui_kit::component::input::InputState>, cx: &App| input.read(cx).value().trim().is_empty();
        if self.symbols.searching {
            self.toggle_symbol_search(window, cx);
        } else if self.todo.help {
            self.todo.help = false;
        } else if self.style_open {
            self.style_open = false;
        } else if self.feeling.open && self.feeling.emojis.is_empty() && empty(&self.feeling.note, cx) {
            self.reset_feeling(window, cx);
        } else if self.lock.open && !self.lock.sealing && empty(&self.lock.password, cx) && empty(&self.lock.repeat, cx) && !self.is_editing() {
            self.reset_lock(window, cx);
        } else if self.schedule.open && empty(&self.schedule.input, cx) {
            self.reset_schedule(window, cx);
        } else if self.is_image_input_open && empty(&self.image_input, cx) {
            self.is_image_input_open = false;
        } else if self.is_link_input_open && empty(&self.link_input, cx) {
            self.is_link_input_open = false;
        } else {
            return false;
        }
        true
    }
}
